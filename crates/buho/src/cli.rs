//! The command line.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Result, bail};
use clap::builder::PossibleValuesParser;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Map, Value, json};

use crate::daemon::{self, Robot};
use crate::{claude, client, login, run};

/// Words of the protocol as choices, so that `--help` lists them.
macro_rules! words {
    ($t:ty) => {
        PossibleValuesParser::new(<$t>::ALL.iter().map(|w| w.slug()))
    };
}

/// A small robot head that shows what your computer is doing.
///
/// Try it without a robot: `buho sim`, and in a second terminal `buho state needs_you --source test`.
#[derive(Debug, Parser)]
#[command(version, max_term_width = 100)]
pub struct Cli {
    #[command(subcommand)]
    what: What,
}

#[derive(Debug, Subcommand)]
enum What {
    /// Simulated robot in the browser, and the daemon
    Sim {
        /// Do not open the browser
        #[arg(long)]
        no_open: bool,
    },
    /// Finds the robot on USB and serves everybody else
    Daemon {
        /// Use this serial port instead of looking for the robot
        #[arg(long)]
        port: Option<String>,
    },
    /// Reports what a program is doing. Silent and quick, also without a daemon
    State(StateArgs),
    /// Forgets a source (`claude/` with everything below it), or all
    Clear { source: Option<String> },
    /// Runs a command and shows working, then done or failed
    Run {
        /// Name of the source [default: run/<program>-<number>]
        #[arg(long)]
        source: Option<String>,
        /// A command that ends within so many seconds is not worth a reaction
        #[arg(long, default_value_t = 0)]
        quick: u64,
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },
    /// What the robot is doing
    Status {
        /// Everything, as JSON
        #[arg(long)]
        json: bool,
    },
    /// Prints every event as a line of JSON
    Events,
    /// The same as a pat on the head
    Seen,
    /// Turns the head: degrees, left and up are positive
    Look {
        #[arg(allow_hyphen_values = true)]
        yaw: f32,
        #[arg(allow_hyphen_values = true, default_value_t = 0.0)]
        pitch: f32,
        /// Seconds to stay there
        #[arg(long, default_value_t = 3.0)]
        hold: f32,
        /// Share of the top speed, 0.05 to 1
        #[arg(long, default_value_t = 0.6)]
        speed: f32,
    },
    /// Shows an expression
    Face {
        #[arg(value_parser = PossibleValuesParser::new(buho_core::FACES))]
        face: String,
        #[arg(long, default_value_t = 3.0)]
        hold: f32,
    },
    /// Shows a picture, a number or up to five letters for some seconds
    Show {
        #[arg(long, value_parser = words!(buho_proto::Icon))]
        icon: Option<String>,
        #[arg(long)]
        count: Option<u32>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long, default_value_t = 3.0)]
        hold: f32,
    },
    /// Plays a move
    Move {
        #[arg(value_parser = words!(buho_proto::MoveName))]
        name: String,
        #[arg(long, default_value_t = 1)]
        times: u8,
    },
    /// Plays a sound, after `buho set --mute off`
    Sound {
        #[arg(value_parser = words!(buho_proto::SoundName))]
        name: String,
    },
    /// Stops everything and lets the servos go
    Stop,
    /// Sound, movement, light and quiet hours. Kept over a restart
    Set(SetArgs),
    /// Tests one part while you build
    Bench {
        #[arg(value_parser = words!(buho_proto::BenchPart))]
        part: String,
    },
    /// Corrects the middle of a servo
    Trim {
        #[arg(value_parser = words!(buho_proto::Joint))]
        joint: String,
        #[arg(allow_hyphen_values = true)]
        degrees: f32,
        /// Keep it in the robot
        #[arg(long)]
        save: bool,
    },
    /// Connects a program to the robot
    Install {
        what: Installable,
        /// Only print the settings, change nothing
        #[arg(long)]
        print: bool,
        /// Another settings file than ~/.claude/settings.json
        #[arg(long)]
        settings: Option<PathBuf>,
    },
    /// Takes back what `install` did
    Uninstall {
        what: Installable,
        #[arg(long)]
        settings: Option<PathBuf>,
    },
    /// Called by other programs, reads their event from the input
    #[command(hide = true)]
    Hook { what: Hooked },
}

#[derive(Debug, Args)]
struct StateArgs {
    #[arg(value_parser = words!(buho_proto::State))]
    state: String,
    /// Who reports: small letters, digits and . _ - /
    #[arg(long, default_value = "cli")]
    source: String,
    #[arg(long, value_parser = words!(buho_proto::Priority))]
    priority: Option<String>,
    /// How many
    #[arg(long)]
    count: Option<u32>,
    #[arg(long, value_parser = words!(buho_proto::Icon))]
    icon: Option<String>,
    /// Only for `working`: forget it after so many seconds
    #[arg(long)]
    ttl: Option<u32>,
    /// Say what is wrong and end with an error, instead of being silent
    #[arg(long)]
    strict: bool,
}

#[derive(Debug, Args)]
#[group(required = true, multiple = true)]
struct SetArgs {
    /// No sound
    #[arg(long)]
    mute: Option<Switch>,
    /// Displays only, the head does not move
    #[arg(long)]
    still: Option<Switch>,
    /// Light of the displays, 1 to 100
    #[arg(long)]
    bright: Option<u8>,
    /// Like 22:00-07:30, or `off`
    #[arg(long)]
    quiet_hours: Option<String>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Switch {
    On,
    Off,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Installable {
    /// Hooks in the settings of Claude Code
    Claude,
    /// Start the daemon at login
    Login,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Hooked {
    Claude,
}

fn ms(seconds: f32) -> u32 {
    (seconds * 1000.0) as u32
}

/// A command with only the fields that are there.
fn command(name: &str, fields: &[(&str, Value)]) -> Value {
    let mut map = Map::from_iter([("do".to_owned(), name.into())]);
    map.extend(fields.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| ((*k).to_owned(), v.clone())));
    map.into()
}

impl Cli {
    /// Does it.
    pub fn run(self) -> Result<ExitCode> {
        let send = |command: Value| -> Result<()> {
            if client::patient("/v1/do", &command)?["limited"] == true {
                eprintln!("buho: that is outside the limits; it goes as far as it can");
            }
            Ok(())
        };
        match self.what {
            What::Sim { no_open } => daemon::run(Robot::Simulated { open: !no_open })?,
            What::Daemon { port } => daemon::run(Robot::Usb(port))?,
            What::State(a) => {
                let c = command(
                    "state",
                    &[
                        ("state", a.state.into()),
                        ("source", a.source.into()),
                        ("priority", a.priority.into()),
                        ("count", a.count.into()),
                        ("icon", a.icon.into()),
                        ("ttl_s", a.ttl.into()),
                    ],
                );
                if let Err(e) = buho_proto::decode(c.to_string().as_bytes()) {
                    bail!("{e}"); // a mistake of the caller is worth a message, a missing robot is not
                }
                if a.strict { send(c)? } else { client::polite(&c) }
            }
            What::Clear { source } => client::polite(&command("clear", &[("source", source.into())])),
            What::Run { source, quick, command } => return run::run(&command, source, Duration::from_secs(quick)),
            What::Status { json } => status(json)?,
            What::Events => client::stream("/v1/events", |line| {
                use std::io::Write as _;
                writeln!(std::io::stdout(), "{line}").is_ok() // `buho events | head` ends without a complaint
            })?,
            What::Seen => send(command("seen", &[]))?,
            What::Look { yaw, pitch, hold, speed } => send(command(
                "look",
                &[("yaw", yaw.into()), ("pitch", pitch.into()), ("speed", speed.into()), ("hold_ms", ms(hold).into())],
            ))?,
            What::Face { face, hold } => send(command("face", &[("face", face.into()), ("hold_ms", ms(hold).into())]))?,
            What::Show { icon, count, text, hold } => send(command(
                "show",
                &[("icon", icon.into()), ("count", count.into()), ("text", text.into()), ("hold_ms", ms(hold).into())],
            ))?,
            What::Move { name, times } => send(command("move", &[("move", name.into()), ("times", times.into())]))?,
            What::Sound { name } => send(command("sound", &[("sound", name.into())]))?,
            What::Stop => send(command("stop", &[]))?,
            What::Set(a) => set(a)?,
            What::Bench { part } => send(command("bench", &[("part", part.into())]))?,
            What::Trim { joint, degrees, save } => {
                send(command("trim", &[("joint", joint.into()), ("deg", degrees.into()), ("save", save.into())]))?;
            }
            What::Install { what: Installable::Claude, print: true, .. } => println!("{}", claude::printed()?),
            What::Install { what: Installable::Claude, settings, .. } => {
                println!(
                    "added to {}\nClaude Code uses it from the next session on.",
                    claude::install(settings)?.display()
                );
            }
            What::Uninstall { what: Installable::Claude, settings } => {
                println!("removed from {}", claude::uninstall(settings)?.display());
            }
            What::Install { what: Installable::Login, .. } => println!("{}", login::install()?),
            What::Uninstall { what: Installable::Login, .. } => println!("{}", login::uninstall()?),
            What::Hook { what: Hooked::Claude } => claude::hook(),
        }
        Ok(ExitCode::SUCCESS)
    }
}

fn set(a: SetArgs) -> Result<()> {
    let switch = |s: Option<Switch>| s.map(|s| matches!(s, Switch::On));
    let hours = a.quiet_hours.map(|h| if h == "off" { String::new() } else { h });
    let all = [
        ("mute", json!(switch(a.mute))),
        ("still", json!(switch(a.still))),
        ("bright", json!(a.bright)),
        ("quiet_hours", json!(hours)),
    ];
    let change: Map<String, Value> =
        all.into_iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.to_owned(), v)).collect();
    let answer = client::patient("/v1/settings", &change.into())?;
    println!("{}", answer["settings"]);
    Ok(())
}

fn status(all: bool) -> Result<()> {
    let (code, s) = client::request("GET", "/v1/status", None, client::PATIENT)?;
    if code != 200 {
        bail!("{}", s["error"].as_str().unwrap_or("no status"));
    }
    if all {
        println!("{}", serde_json::to_string_pretty(&s)?);
        return Ok(());
    }
    let (robot, report) = (&s["robot"], &s["report"]);
    match (robot["sim"].as_bool(), s["connected"].as_bool()) {
        (Some(true), _) => println!("robot: simulated"),
        (_, Some(true)) => println!("robot: {}, firmware {}, reset: {}", robot["serial"], robot["fw"], robot["reset"]),
        _ => println!("robot: not connected"),
    }
    if report.is_object() {
        let sleeps = if report["asleep"] == true { ", asleep" } else { "" };
        println!("shows: {}{sleeps}", report["state"].as_str().unwrap_or("?"));
    }
    for x in s["states"].as_array().into_iter().flatten() {
        let seen = if x["seen"] == true { " (seen)" } else { "" };
        let text = |k: &str| x[k].as_str().unwrap_or("?").to_owned();
        println!("  {} {}{seen}, {} s", text("source"), text("state"), x["since_s"]);
    }
    Ok(())
}
