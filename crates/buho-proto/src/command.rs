//! What the computer sends.

use crate::wire::{self, WireCommand, Word};
use crate::{
    BenchPart, Code, Eye, FaceName, HOLD_MAX_MS, Icon, Joint, LINE_MAX, Line, MoveName, PAGE_BYTES, PAGES, Priority,
    Rejected, SoundName, Source, State, Text,
};

/// A checked command. A line that does not become one is refused whole.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// "Who are you?" The answer is [`crate::Event::Info`].
    Hello {
        /// Protocol version of the computer.
        v: u8,
    },
    /// "I am still here." Without any line for some seconds the robot falls asleep.
    Beat,
    /// Asks for [`crate::Event::Report`].
    Status,
    /// What a program is doing.
    State(StateReport),
    /// Forget one source, everything below it (`claude/`), or all of them.
    Clear {
        /// `None` is all.
        source: Option<Source>,
    },
    /// The same as a pat on the head.
    Seen,
    /// Turns the head to an angle.
    Look(Look),
    /// Shows an expression.
    Face {
        /// Slug of the expression.
        face: FaceName,
        /// For how long.
        hold_ms: u32,
    },
    /// Shows a picture, a number or a short text instead of the eyes.
    Show(Show),
    /// One eighth of a drawing: 128 columns, 8 dots high, the lowest bit on top. Shown by `show` with `drawing`.
    Page(Page),
    /// Plays a move.
    Move {
        /// Which.
        name: MoveName,
        /// How often, 1 to 5.
        times: u8,
    },
    /// Plays a sound, if the robot has a buzzer and is not muted.
    Sound {
        /// Which.
        sound: SoundName,
    },
    /// How much the robot may do.
    Mode(Mode),
    /// Drops every raw command, stops and lets the servos go.
    Stop,
    /// Tests one part.
    Bench {
        /// Which.
        part: BenchPart,
    },
    /// Corrects the middle of a servo.
    Trim {
        /// Which.
        joint: Joint,
        /// Degrees added to every angle of this joint, -20 to 20.
        deg: f32,
        /// Keep it after the plug is pulled.
        save: bool,
    },
}

/// Body of `state`.
#[derive(Clone, Debug, PartialEq)]
pub struct StateReport {
    /// What.
    pub state: State,
    /// Who.
    pub source: Source,
    /// How important.
    pub priority: Priority,
    /// How many: unread messages, failed tests.
    pub count: Option<u32>,
    /// Picture next to the number.
    pub icon: Option<Icon>,
    /// Only for `working`: forget it after this many seconds without news.
    pub ttl_s: Option<u32>,
}

impl StateReport {
    /// A plain report.
    pub const fn new(state: State, source: Source) -> Self {
        Self { state, source, priority: Priority::Normal, count: None, icon: None, ttl_s: None }
    }
}

/// Body of `look`. Angles outside the limits are moved to the limit, and the answer says so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Degrees, positive is the robot's left. `None` keeps it.
    pub yaw: Option<f32>,
    /// Degrees, positive is up. `None` keeps it.
    pub pitch: Option<f32>,
    /// Share of the top speed, 0.05 to 1.
    pub speed: f32,
    /// How long to stay there.
    pub hold_ms: u32,
}

/// Body of `show`. At least one of the first three, or `drawing`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Show {
    /// Picture for the display on the robot's right, which is the first one a person reads.
    pub icon: Option<Icon>,
    /// A number.
    pub count: Option<u32>,
    /// Up to five letters: `12:30`, `42%`. Instead of the number.
    pub text: Option<Text>,
    /// The picture sent with `page`.
    pub drawing: bool,
    /// For how long.
    pub hold_ms: u32,
}

/// Body of `page`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    /// Which display.
    pub eye: Eye,
    /// 0 (top) to 7.
    pub page: u8,
    /// 128 columns.
    pub data: [u8; PAGE_BYTES],
}

/// Body of `mode`. What is not there stays as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mode {
    /// No sound. The robot starts muted.
    pub mute: Option<bool>,
    /// "Displays only": the head does not move.
    pub still: Option<bool>,
    /// Quiet hours: dark, still, silent. Only `needs_you` shows, without asking again.
    pub quiet: Option<bool>,
    /// Brightness of the displays, 1 to 100.
    pub bright: Option<u8>,
}

const HOLD_DEFAULT_MS: u32 = 3000;
const COUNT_MAX: u32 = 9999;
const TTL_MAX_S: u32 = 86_400;
const TRIM_MAX_DEG: f32 = 20.0;

fn bad(about: &'static str) -> Rejected {
    Rejected::new(Code::BadValue, about)
}

fn need<T>(value: Option<T>, about: &'static str) -> Result<T, Rejected> {
    value.ok_or(Rejected::new(Code::MissingField, about))
}

fn word<T, const N: usize>(
    value: Option<&Word<N>>,
    about: &'static str,
    from: impl Fn(&str) -> Option<T>,
) -> Result<Option<T>, Rejected> {
    value.map(|w| w.as_str().and_then(from).ok_or(bad(about))).transpose()
}

fn within(value: Option<u32>, max: u32, about: &'static str) -> Result<Option<u32>, Rejected> {
    match value {
        Some(v) if v > max => Err(bad(about)),
        v => Ok(v),
    }
}

fn number(value: Option<f32>, about: &'static str) -> Result<Option<f32>, Rejected> {
    match value {
        Some(v) if !v.is_finite() => Err(bad(about)),
        v => Ok(v),
    }
}

fn source(w: &WireCommand) -> Result<Option<Source>, Rejected> {
    w.source.as_ref().map(|s| Source::new(s.as_str().unwrap_or(""))).transpose()
}

/// Reads one line without its line end. Returns the `id` for the answer, and the command.
pub fn decode(line: &[u8]) -> Result<(Option<u32>, Command), Rejected> {
    if line.len() > LINE_MAX {
        return Err(Rejected::new(Code::TooLong, "line"));
    }
    let w: WireCommand = wire::read(line)?;
    let id = w.id;
    check(&w).map(|c| (id, c)).map_err(|e| e.with_id(id))
}

fn check(w: &WireCommand) -> Result<Command, Rejected> {
    let hold_ms = within(w.hold_ms, HOLD_MAX_MS, "hold_ms")?.unwrap_or(HOLD_DEFAULT_MS);
    Ok(match w.kind.as_str().unwrap_or("") {
        "hello" => Command::Hello { v: w.v.unwrap_or(1) },
        "beat" => Command::Beat,
        "status" => Command::Status,
        "seen" => Command::Seen,
        "stop" => Command::Stop,
        "clear" => Command::Clear { source: source(w)? },
        "state" => Command::State(StateReport {
            state: need(word(w.state.as_ref(), "state", State::from_slug)?, "state")?,
            source: need(source(w)?, "source")?,
            priority: word(w.priority.as_ref(), "priority", Priority::from_slug)?.unwrap_or(Priority::Normal),
            count: within(w.count, COUNT_MAX, "count")?,
            icon: word(w.icon.as_ref(), "icon", Icon::from_slug)?,
            ttl_s: within(w.ttl_s, TTL_MAX_S, "ttl_s")?,
        }),
        "look" => {
            let (yaw, pitch) = (number(w.yaw, "yaw")?, number(w.pitch, "pitch")?);
            if yaw.is_none() && pitch.is_none() {
                return Err(Rejected::new(Code::MissingField, "yaw"));
            }
            let speed = number(w.speed, "speed")?.unwrap_or(0.6);
            if !(0.05..=1.0).contains(&speed) {
                return Err(bad("speed"));
            }
            Command::Look(Look { yaw, pitch, speed, hold_ms })
        }
        "face" => Command::Face {
            face: need(word(w.face.as_ref(), "face", |s| FaceName::try_from(s).ok())?, "face")?,
            hold_ms,
        },
        "show" => {
            let show = Show {
                icon: word(w.icon.as_ref(), "icon", Icon::from_slug)?,
                count: within(w.count, COUNT_MAX, "count")?,
                text: word(w.text.as_ref(), "text", text)?,
                drawing: w.drawing.unwrap_or(false),
                hold_ms,
            };
            if show.icon.is_none() && show.count.is_none() && show.text.is_none() && !show.drawing {
                return Err(Rejected::new(Code::MissingField, "icon"));
            }
            Command::Show(show)
        }
        "page" => Command::Page(Page {
            eye: need(word(w.eye.as_ref(), "eye", Eye::from_slug)?, "eye")?,
            page: need(w.page, "page").and_then(|p| if p < PAGES { Ok(p) } else { Err(bad("page")) })?,
            data: need(word(w.data.as_ref(), "data", base64::decode)?, "data")?,
        }),
        "move" => Command::Move {
            name: need(word(w.move_name.as_ref(), "move", MoveName::from_slug)?, "move")?,
            times: match w.times.unwrap_or(1) {
                n @ 1..=5 => n,
                _ => return Err(bad("times")),
            },
        },
        "sound" => Command::Sound { sound: need(word(w.sound.as_ref(), "sound", SoundName::from_slug)?, "sound")? },
        "mode" => {
            if w.bright.is_some_and(|b| !(1..=100).contains(&b)) {
                return Err(bad("bright"));
            }
            Command::Mode(Mode { mute: w.mute, still: w.still, quiet: w.quiet, bright: w.bright })
        }
        "bench" => Command::Bench { part: need(word(w.part.as_ref(), "part", BenchPart::from_slug)?, "part")? },
        "trim" => {
            let deg = need(number(w.deg, "deg")?, "deg")?;
            if deg.abs() > TRIM_MAX_DEG {
                return Err(bad("deg"));
            }
            Command::Trim {
                joint: need(word(w.joint.as_ref(), "joint", Joint::from_slug)?, "joint")?,
                deg,
                save: w.save.unwrap_or(false),
            }
        }
        _ => return Err(Rejected::new(Code::UnknownCommand, "do")),
    })
}

/// The marks the displays can draw, besides letters and digits.
pub const MARKS: &str = " !#%*+,-./:<=>?";

fn text(s: &str) -> Option<Text> {
    let ok = !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || MARKS.contains(c));
    if ok { Text::try_from(s).ok() } else { None }
}

/// Writes one command as a line, without the line end.
pub fn encode(command: &Command, id: Option<u32>) -> Line {
    let mut w = WireCommand::new(match command {
        Command::Hello { .. } => "hello",
        Command::Beat => "beat",
        Command::Status => "status",
        Command::State(_) => "state",
        Command::Clear { .. } => "clear",
        Command::Seen => "seen",
        Command::Look(_) => "look",
        Command::Face { .. } => "face",
        Command::Show(_) => "show",
        Command::Page(_) => "page",
        Command::Move { .. } => "move",
        Command::Sound { .. } => "sound",
        Command::Mode(_) => "mode",
        Command::Stop => "stop",
        Command::Bench { .. } => "bench",
        Command::Trim { .. } => "trim",
    });
    w.id = id;
    match command {
        Command::Beat | Command::Status | Command::Seen | Command::Stop => {}
        Command::Hello { v } => w.v = Some(*v),
        Command::State(s) => {
            w.state = Some(Word::new(s.state.slug()));
            w.source = Some(Word::new(s.source.as_str()));
            w.priority = (s.priority != Priority::Normal).then(|| Word::new(s.priority.slug()));
            w.count = s.count;
            w.icon = s.icon.map(|i| Word::new(i.slug()));
            w.ttl_s = s.ttl_s;
        }
        Command::Clear { source } => w.source = source.as_ref().map(|s| Word::new(s.as_str())),
        Command::Look(l) => {
            (w.yaw, w.pitch, w.speed, w.hold_ms) = (l.yaw, l.pitch, Some(l.speed), Some(l.hold_ms));
        }
        Command::Face { face, hold_ms } => (w.face, w.hold_ms) = (Some(Word::new(face)), Some(*hold_ms)),
        Command::Show(s) => {
            w.icon = s.icon.map(|i| Word::new(i.slug()));
            w.count = s.count;
            w.text = s.text.as_ref().map(|t| Word::new(t));
            w.drawing = s.drawing.then_some(true);
            w.hold_ms = Some(s.hold_ms);
        }
        Command::Page(p) => {
            w.eye = Some(Word::new(p.eye.slug()));
            w.page = Some(p.page);
            w.data = Some(base64::encode(&p.data));
        }
        Command::Move { name, times } => (w.move_name, w.times) = (Some(Word::new(name.slug())), Some(*times)),
        Command::Sound { sound } => w.sound = Some(Word::new(sound.slug())),
        Command::Mode(m) => (w.mute, w.still, w.quiet, w.bright) = (m.mute, m.still, m.quiet, m.bright),
        Command::Bench { part } => w.part = Some(Word::new(part.slug())),
        Command::Trim { joint, deg, save } => {
            (w.joint, w.deg, w.save) = (Some(Word::new(joint.slug())), Some(*deg), Some(*save));
        }
    }
    wire::write(&w)
}

/// Standard base64 with padding, only for one page: 128 bytes are 172 letters.
mod base64 {
    use super::{PAGE_BYTES, Word};

    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const TEXT: usize = PAGE_BYTES.div_ceil(3) * 4;

    pub(super) fn encode(data: &[u8; PAGE_BYTES]) -> Word<176> {
        let mut out = heapless::String::<176>::new();
        for c in data.chunks(3) {
            let n = u32::from(c[0]) << 16
                | c.get(1).map_or(0, |b| u32::from(*b) << 8)
                | c.get(2).map_or(0, |b| u32::from(*b));
            for i in 0..4 {
                let letter = if i <= c.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] } else { b'=' };
                let _ = out.push(letter as char); // 172 letters into 176
            }
        }
        Word::Fits(out)
    }

    pub(super) fn decode(text: &str) -> Option<[u8; PAGE_BYTES]> {
        let text = text.as_bytes();
        if text.len() != TEXT || !text.ends_with(b"=") || text[TEXT - 2] == b'=' {
            return None;
        }
        let mut out = [0u8; PAGE_BYTES];
        for (quad, to) in text.chunks(4).zip(out.chunks_mut(3)) {
            let mut n = 0u32;
            for (i, b) in quad.iter().enumerate() {
                let v = if *b == b'=' && i > to.len() { 0 } else { LETTERS.iter().position(|l| l == b)? };
                n = n << 6 | v as u32;
            }
            for (i, t) in to.iter_mut().enumerate() {
                *t = (n >> (16 - 8 * i)) as u8;
            }
        }
        Some(out)
    }
}
