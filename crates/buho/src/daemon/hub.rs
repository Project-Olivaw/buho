//! The middle of the daemon: everybody's reports go in, one robot gets them, everybody hears the events.
//!
//! The hub remembers what stands, so a robot that is plugged in later, or again, is up to date after a moment.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use buho_proto::{Command, Event, Info, Mode, State, StateReport, VERSION, encode, encode_event};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};

use crate::home::{self, Settings};

/// A line for the robot or from it.
pub type Line = Arc<str>;

/// Sources the hub remembers. The robot shows sixteen.
const SOURCES_MAX: usize = 64;

struct Standing {
    report: StateReport,
    news: Instant,
    seen: bool,
}

#[derive(Default)]
struct Shared {
    robot: Option<(Info, mpsc::Sender<Line>)>,
    /// The last report of the robot, as it came.
    report: Option<Value>,
    states: BTreeMap<String, Standing>,
    settings: Settings,
    quiet: bool,
}

/// Shared by the web server, the link to the robot and the clock.
pub struct Hub {
    shared: Mutex<Shared>,
    events: broadcast::Sender<Line>,
}

/// Why the robot did not get a command.
pub struct NoRobot;

impl Hub {
    pub fn new(settings: Settings) -> Self {
        let shared = Shared { settings, ..Shared::default() };
        Self { shared: Mutex::new(shared), events: broadcast::Sender::new(256) }
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Everything the robot says, and `robot` messages of the daemon itself.
    pub fn listen(&self) -> broadcast::Receiver<Line> {
        self.events.subscribe()
    }

    fn tell(&self, line: Line) {
        let _ = self.events.send(line); // nobody listens: fine
    }

    /// A robot said who it is. Brings it up to date.
    pub fn connected(&self, info: Info, to_robot: mpsc::Sender<Line>) {
        let mut s = self.lock();
        let line: Line = text(&encode_event(&Event::Info(info.clone())));
        s.robot = Some((info, to_robot));
        s.report = None;
        s.states.retain(|_, x| !x.expired());
        let mode = s.mode();
        s.send(&Command::Mode(mode));
        let again: Vec<Command> =
            s.states.values().filter(|x| !x.seen).map(|x| Command::State(x.with_time_left())).collect();
        for command in &again {
            s.send(command);
        }
        drop(s);
        self.tell(line);
        self.tell(json!({"ev": "robot", "connected": true}).to_string().into());
    }

    /// The robot is gone.
    pub fn disconnected(&self) {
        let mut s = self.lock();
        s.report = None;
        if s.robot.take().is_some() {
            drop(s);
            self.tell(json!({"ev": "robot", "connected": false}).to_string().into());
        }
    }

    /// A line from the robot that was understood.
    pub fn heard(&self, event: &Event) {
        let line = text(&encode_event(event));
        {
            let mut s = self.lock();
            match event {
                Event::Report(_) => s.report = serde_json::from_str(&line).ok(),
                Event::Touch { seen, .. } if *seen > 0 => {
                    for x in s.states.values_mut().filter(|x| x.report.state == State::NeedsYou) {
                        x.seen = true;
                    }
                }
                _ => {}
            }
        }
        self.tell(line);
    }

    /// A command from a program. States are remembered without a robot, everything else needs one. Returns whether a robot got it and whether an
    /// angle is outside its limits.
    pub fn command(&self, command: &Command) -> Result<(bool, bool), NoRobot> {
        let mut s = self.lock();
        match command {
            Command::State(r) => s.remember(r),
            Command::Clear { source } => {
                s.states.retain(|_, x| source.as_ref().is_some_and(|p| !x.report.source.matches(p)));
            }
            Command::Seen => s.states.values_mut().for_each(|x| x.seen = true),
            _ if s.robot.is_none() => return Err(NoRobot),
            _ => {}
        }
        let outside = |v: Option<f32>, (lo, hi): (f32, f32)| v.is_some_and(|v| v < lo || v > hi);
        let limited = match (command, &s.robot) {
            (Command::Look(l), Some((info, _))) => outside(l.yaw, info.yaw) || outside(l.pitch, info.pitch),
            _ => false,
        };
        Ok((s.send(command), limited))
    }

    /// Changes the settings, keeps them and tells the robot.
    pub fn set(&self, settings: Settings, quiet: bool) -> anyhow::Result<()> {
        home::save(&settings)?;
        let mut s = self.lock();
        (s.settings, s.quiet) = (settings, quiet);
        let mode = s.mode();
        s.send(&Command::Mode(mode));
        Ok(())
    }

    pub fn settings(&self) -> Settings {
        self.lock().settings.clone()
    }

    /// The clock says whether it is a quiet hour.
    pub fn set_quiet(&self, quiet: bool) {
        let mut s = self.lock();
        if s.quiet != quiet {
            s.quiet = quiet;
            s.send(&Command::Mode(Mode { quiet: Some(quiet), ..Mode::default() }));
        }
    }

    /// The sign of life.
    pub fn beat(&self) {
        self.lock().send(&Command::Beat);
    }

    /// Asks the robot how it is and waits a moment for the answer. The robot reports by itself only when what it shows changes, so without this
    /// the angles in a status would be old.
    pub async fn refresh(&self) {
        let mut events = self.listen();
        if !self.lock().send(&Command::Status) {
            return;
        }
        let answer = async {
            while let Ok(line) = events.recv().await {
                if line.starts_with("{\"ev\":\"report\"") {
                    return;
                }
            }
        };
        let _ = tokio::time::timeout(Duration::from_millis(150), answer).await;
    }

    /// Everything about now, for `status`.
    pub fn status(&self) -> Value {
        let s = self.lock();
        let info = s.robot.as_ref().map(|(i, _)| i.clone());
        let info: Option<Value> = info.and_then(|i| serde_json::from_slice(&encode_event(&Event::Info(i))).ok());
        let states: Vec<Value> = s
            .states
            .values()
            .filter(|x| !x.expired())
            .map(|x| {
                json!({
                    "source": x.report.source.as_str(), "state": x.report.state.slug(), "seen": x.seen,
                    "since_s": x.news.elapsed().as_secs(),
                })
            })
            .collect();
        json!({
            "version": env!("CARGO_PKG_VERSION"), "protocol": VERSION, "connected": info.is_some(), "robot": info,
            "report": s.report, "states": states, "settings": s.settings, "quiet_now": s.quiet,
        })
    }
}

impl Standing {
    fn left(&self) -> Option<Duration> {
        let ttl = self.report.ttl_s.unwrap_or(buho_params::BEHAVIOUR_WORKING_TTL_S);
        Duration::from_secs(ttl.into()).checked_sub(self.news.elapsed())
    }

    fn expired(&self) -> bool {
        self.report.state == State::Working && self.left().is_none()
    }

    fn with_time_left(&self) -> StateReport {
        let mut r = self.report.clone();
        if r.state == State::Working {
            r.ttl_s = self.left().map(|d| d.as_secs() as u32);
        }
        r
    }
}

impl Shared {
    fn mode(&self) -> Mode {
        Mode {
            mute: Some(self.settings.mute),
            still: Some(self.settings.still),
            quiet: Some(self.quiet),
            bright: Some(self.settings.bright.clamp(1, 100)),
        }
    }

    /// Only what stands is remembered: a `done` from an hour ago is no news.
    fn remember(&mut self, r: &StateReport) {
        let name = r.source.as_str();
        if !matches!(r.state, State::Working | State::NeedsYou) {
            self.states.remove(name);
            return;
        }
        let seen = self.states.get(name).is_some_and(|x| x.seen && x.report.state == r.state);
        if self.states.len() >= SOURCES_MAX && !self.states.contains_key(name) {
            self.states.retain(|_, x| !x.expired());
            let oldest = self.states.iter().min_by_key(|(_, x)| (x.report.state as u8, x.news)).map(|(k, _)| k.clone());
            if self.states.len() >= SOURCES_MAX
                && let Some(oldest) = oldest
            {
                self.states.remove(&oldest);
            }
        }
        self.states.insert(name.to_owned(), Standing { report: r.clone(), news: Instant::now(), seen });
    }

    /// Never waits: a robot that does not read fast enough loses the line, not the program that sent it.
    fn send(&mut self, command: &Command) -> bool {
        self.robot.as_ref().is_some_and(|(_, tx)| tx.try_send(text(&encode(command, None))).is_ok())
    }
}

fn text(line: &[u8]) -> Line {
    String::from_utf8_lossy(line).into()
}
