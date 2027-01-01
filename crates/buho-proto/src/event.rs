//! What the robot sends.

use crate::wire::{self, WireEvent, Word};
use crate::{BenchPart, Code, LINE_MAX, Line, Rejected, Source, State, TouchKind};

/// A message from the robot.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Who it is: after `hello`, and once by itself when the port opens.
    Info(Info),
    /// A line with an `id` was accepted.
    Ack {
        /// The same `id`.
        id: u32,
        /// An angle was moved to its limit.
        limited: bool,
    },
    /// A line was refused. Sent with or without an `id`.
    Error {
        /// The `id`, when there was one.
        id: Option<u32>,
        /// Kind of mistake.
        code: Code,
        /// The field.
        about: heapless::String<16>,
    },
    /// Somebody touched the head.
    Touch {
        /// How.
        kind: TouchKind,
        /// How many waiting sources this marked as seen.
        seen: u8,
    },
    /// What it is doing: after `status`, and by itself when `state` or `asleep` changes.
    Report(Report),
    /// A reading in bench mode.
    Bench {
        /// Of which part.
        part: BenchPart,
        /// The raw number.
        value: i32,
    },
}

/// Body of `info`.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    /// One of [`crate::ROBOTS`].
    pub robot: heapless::String<16>,
    /// Protocol version.
    pub v: u8,
    /// Version of the firmware.
    pub fw: heapless::String<16>,
    /// Six letters from the chip's own number.
    pub serial: heapless::String<16>,
    /// It is the simulator.
    pub sim: bool,
    /// Why it started: `power`, `software`, `watchdog`, `brownout`, `panic`, `other`.
    pub reset: heapless::String<16>,
    /// Lowest and highest yaw, degrees.
    pub yaw: (f32, f32),
    /// Lowest and highest pitch, degrees.
    pub pitch: (f32, f32),
    /// The left and the right display answer.
    pub eyes: (bool, bool),
}

/// Body of `report`.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// The state it shows now.
    pub state: State,
    /// Whose.
    pub source: Option<Source>,
    /// How many sources still need an answer, seen or not.
    pub waiting: u8,
    /// It sleeps.
    pub asleep: bool,
    /// Where the head is, degrees. Commanded, not measured: these servos do not answer.
    pub yaw: f32,
    /// The same for pitch.
    pub pitch: f32,
    /// The servos get a signal.
    pub servos: bool,
    /// No sound.
    pub mute: bool,
    /// Displays only.
    pub still: bool,
    /// Quiet hours.
    pub quiet: bool,
    /// Seconds since it started.
    pub up_s: u32,
}

/// Writes one event as a line, without the line end.
pub fn encode_event(event: &Event) -> Line {
    let w = match event {
        Event::Info(i) => {
            let mut w = WireEvent::new("info");
            w.robot = Some(Word::new(&i.robot));
            w.v = Some(i.v);
            w.fw = Some(Word::new(&i.fw));
            w.serial = Some(Word::new(&i.serial));
            w.sim = Some(i.sim);
            w.reset = Some(Word::new(&i.reset));
            (w.yaw_min, w.yaw_max) = (Some(i.yaw.0), Some(i.yaw.1));
            (w.pitch_min, w.pitch_max) = (Some(i.pitch.0), Some(i.pitch.1));
            (w.eye_left, w.eye_right) = (Some(i.eyes.0), Some(i.eyes.1));
            w
        }
        Event::Ack { id, limited } => {
            let mut w = WireEvent::new("ack");
            w.id = Some(*id);
            w.limited = limited.then_some(true);
            w
        }
        Event::Error { id, code, about } => {
            let mut w = WireEvent::new("error");
            w.id = *id;
            w.code = Some(*code);
            w.about = Some(Word::new(about));
            w
        }
        Event::Touch { kind, seen } => {
            let mut w = WireEvent::new("touch");
            w.touch = Some(Word::new(kind.slug()));
            w.seen = Some(*seen);
            w
        }
        Event::Report(r) => {
            let mut w = WireEvent::new("report");
            w.state = Some(Word::new(r.state.slug()));
            w.source = r.source.as_ref().map(|s| Word::new(s.as_str()));
            w.waiting = Some(r.waiting);
            w.asleep = Some(r.asleep);
            (w.yaw, w.pitch) = (Some(r.yaw), Some(r.pitch));
            w.servos = Some(r.servos);
            (w.mute, w.still, w.quiet) = (Some(r.mute), Some(r.still), Some(r.quiet));
            w.up_s = Some(r.up_s);
            w
        }
        Event::Bench { part, value } => {
            let mut w = WireEvent::new("bench");
            w.part = Some(Word::new(part.slug()));
            w.value = Some(*value);
            w
        }
    };
    wire::write(&w)
}

/// Reads one line from the robot, without its line end.
pub fn decode_event(line: &[u8]) -> Result<Event, Rejected> {
    if line.len() > LINE_MAX {
        return Err(Rejected::new(Code::TooLong, "line"));
    }
    let w: WireEvent = wire::read(line)?;
    let missing = |about| Rejected::new(Code::MissingField, about);
    let text = |t: &Option<Word<16>>, about| {
        t.as_ref().and_then(Word::as_str).and_then(|s| heapless::String::<16>::try_from(s).ok()).ok_or(missing(about))
    };
    let slug = |t: &Option<Word<16>>| {
        let text = t.as_ref().and_then(Word::as_str).unwrap_or("");
        heapless::String::<16>::try_from(text).unwrap_or_default()
    };
    Ok(match w.kind.as_str().unwrap_or("") {
        "info" => Event::Info(Info {
            robot: text(&w.robot, "robot")?,
            v: w.v.ok_or(missing("v"))?,
            fw: text(&w.fw, "fw")?,
            serial: text(&w.serial, "serial")?,
            sim: w.sim.unwrap_or(false),
            reset: text(&w.reset, "reset")?,
            yaw: (w.yaw_min.ok_or(missing("yaw_min"))?, w.yaw_max.ok_or(missing("yaw_max"))?),
            pitch: (w.pitch_min.ok_or(missing("pitch_min"))?, w.pitch_max.ok_or(missing("pitch_max"))?),
            eyes: (w.eye_left.unwrap_or(false), w.eye_right.unwrap_or(false)),
        }),
        "ack" => Event::Ack { id: w.id.ok_or(missing("id"))?, limited: w.limited.unwrap_or(false) },
        "error" => Event::Error { id: w.id, code: w.code.ok_or(missing("code"))?, about: text(&w.about, "about")? },
        "touch" => Event::Touch {
            kind: TouchKind::from_slug(&slug(&w.touch)).ok_or(missing("touch"))?,
            seen: w.seen.unwrap_or(0),
        },
        "report" => Event::Report(Report {
            state: State::from_slug(&slug(&w.state)).ok_or(missing("state"))?,
            source: w.source.as_ref().map(|s| Source::new(s.as_str().unwrap_or(""))).transpose()?,
            waiting: w.waiting.unwrap_or(0),
            asleep: w.asleep.unwrap_or(false),
            yaw: w.yaw.unwrap_or(0.0),
            pitch: w.pitch.unwrap_or(0.0),
            servos: w.servos.unwrap_or(false),
            mute: w.mute.unwrap_or(false),
            still: w.still.unwrap_or(false),
            quiet: w.quiet.unwrap_or(false),
            up_s: w.up_s.unwrap_or(0),
        }),
        "bench" => Event::Bench {
            part: BenchPart::from_slug(&slug(&w.part)).ok_or(missing("part"))?,
            value: w.value.ok_or(missing("value"))?,
        },
        _ => return Err(Rejected::new(Code::UnknownCommand, "ev")),
    })
}
