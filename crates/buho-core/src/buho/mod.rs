//! The robot as a whole.

mod commands;
mod face;
mod react;

use buho_params as p;
use buho_proto::{Event, Eye, Joint, Report, Source, State, TouchKind};
use eyes_core::rng::Rng;
use eyes_core::{Animator, Face};
use heapless::Deque;
use voice_core::Phrase;

use crate::bench::Bench;
use crate::board::{Board, Standing};
use crate::card::{Card, PageData};
use crate::motion::{Angles, Motion};
use crate::moves::Move;
use crate::touch::{Gesture, Sense};
use crate::{Ms, servo};

pub use face::Picture;

/// Who this robot is. Told by the firmware or the simulator.
#[derive(Clone, Debug)]
pub struct Identity {
    /// Version of the program.
    pub fw: &'static str,
    /// Letters from the chip's own number.
    pub serial: heapless::String<16>,
    /// It is the simulator.
    pub sim: bool,
    /// Why it started.
    pub reset: &'static str,
}

/// Correction of the middle of each servo, degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trims {
    /// Yaw.
    pub yaw: f32,
    /// Pitch.
    pub pitch: f32,
}

/// What the servos and the LED get for the next 20 ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Commanded yaw and pitch, degrees.
    pub at: Angles,
    /// Length of the pulse for yaw and pitch in microseconds, `None` for no signal.
    pub pulse_us: [Option<u32>; 2],
    /// The LED on the board.
    pub led: bool,
}

/// What both displays get besides pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screens {
    /// Lit at all.
    pub on: bool,
    /// Register value of the SSD1306.
    pub contrast: u8,
}

#[derive(Clone, Copy, Debug)]
struct ModeNow {
    mute: bool,
    still: bool,
    quiet: bool,
    bright: u8,
}

#[derive(Clone, Copy, Debug)]
struct Playing {
    data: Move,
    since: Ms,
    mirrored: bool,
    /// How often it still has to start again.
    left: u8,
}

#[derive(Clone, Copy, Debug)]
struct RawLook {
    at: Angles,
    speed: f32,
    until: Ms,
}

#[derive(Clone, Debug)]
struct OnShow {
    /// Left, right. `None` keeps the eye.
    cards: [Option<Card>; 2],
    drawing: bool,
    until: Ms,
}

/// The mind. Feed it lines, touches and time; read poses, pictures, sounds and events.
#[derive(Clone, Debug)]
pub struct Buho {
    id: Identity,
    eyes_there: (bool, bool),
    trims: Trims,
    trims_to_save: bool,
    board: Board,
    motion: Motion,
    sense: Sense,
    gesture: Gesture,
    touch_raw: u32,
    rng: Rng,
    mode: ModeNow,
    /// Last line from the computer. `None` before the first one and after it went silent.
    host: Option<Ms>,
    /// Last time something happened.
    active: Ms,
    /// Somebody wants to be left alone: sleep until the next event.
    snooze: bool,
    /// Asleep since.
    asleep: Option<Ms>,
    reaction: Option<(State, Source, Ms)>,
    playing: Option<Playing>,
    raw_look: Option<RawLook>,
    raw_face: Option<(eyes_core::Expression, Ms)>,
    show: Option<OnShow>,
    /// Eyes to play when the picture is gone.
    face_next: Option<(Ms, eyes_core::Expression)>,
    drawing: [[PageData; 8]; 2],
    bench: Option<Bench>,
    fidget_at: Ms,
    /// Next time the eyes underline what stands.
    accent_at: Ms,
    animator: Animator,
    eyes_since: Ms,
    face: Face,
    events: Deque<Event, 8>,
    sound: Option<Phrase>,
    told: Option<(State, Option<Source>, bool, u8)>,
}

/// Where the head is parked before the servos are switched off for long, and so where it starts.
pub const PARKED: Angles = [0.0, p::ATTITUDES_SLEEP_PITCH_DEG];

impl Buho {
    /// A robot that was just switched on: parked, asleep, waiting for a computer. `seed` makes each one a little different.
    pub fn new(id: Identity, trims: Trims, seed: u32) -> Self {
        let mut animator = Animator::new(seed);
        animator.cue(0, eyes_core::Cue { expression: eyes_core::Expression::Sleep, seed });
        animator.cue(0, eyes_core::Cue { expression: eyes_core::Expression::Boot, seed });
        Self {
            id,
            eyes_there: (true, !crate::ONE_DISPLAY),
            trims,
            trims_to_save: false,
            board: Board::default(),
            motion: Motion::new(PARKED),
            sense: Sense::default(),
            gesture: Gesture::default(),
            touch_raw: 0,
            rng: Rng::new(seed ^ 0xb0dd_7000),
            mode: ModeNow { mute: true, still: false, quiet: false, bright: p::BEHAVIOUR_BRIGHT_PERCENT as u8 },
            host: None,
            active: 0,
            snooze: false,
            asleep: Some(0),
            reaction: None,
            playing: None,
            raw_look: None,
            raw_face: None,
            show: None,
            face_next: None,
            drawing: [[[0; 128]; 8]; 2],
            bench: None,
            fidget_at: 0,
            accent_at: 0,
            animator,
            eyes_since: 0,
            face: Face::OFF,
            events: Deque::new(),
            sound: None,
            told: None,
        }
    }

    /// Which displays answer, for `info`.
    pub const fn set_eyes_there(&mut self, left: bool, right: bool) {
        self.eyes_there = (left, right && !crate::ONE_DISPLAY);
    }

    /// The next message for the computer.
    pub fn next_event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// A sound to play now. Never while muted or in quiet hours, except in bench mode.
    pub const fn take_sound(&mut self) -> Option<Phrase> {
        self.sound.take()
    }

    /// Trims to write into the flash.
    pub fn take_trims_to_save(&mut self) -> Option<Trims> {
        core::mem::take(&mut self.trims_to_save).then_some(self.trims)
    }

    /// Whether it sleeps.
    pub const fn is_asleep(&self) -> bool {
        self.asleep.is_some()
    }

    fn emit(&mut self, event: Event) {
        if self.events.is_full() {
            self.events.pop_front();
        }
        let _ = self.events.push_back(event);
    }

    /// One raw reading of the touch wire.
    pub fn feel(&mut self, now: Ms, raw: u32) {
        self.touch_raw = raw;
        let down = self.sense.feed(raw);
        self.touch(now, down);
    }

    /// Whether a hand is on the head.
    pub fn touch(&mut self, now: Ms, down: bool) {
        if let Some(kind) = self.gesture.feed(now, down)
            && self.bench.is_none()
        {
            self.touched(now, kind);
        }
    }

    /// One control period: 20 ms.
    pub fn tick(&mut self, now: Ms) -> Pose {
        if self.host.is_some_and(|t| now >= t + Ms::from(p::MOTION_HOST_TIMEOUT_S) * 1000) {
            self.host_lost(now);
        }
        self.board.tick(now);
        if let Some(b) = self.bench {
            return self.bench_tick(now, b);
        }
        self.react(now);
        self.sleep_or_wake(now);
        self.look_alive(now);
        let (target, share) = self.target(now);
        let on = self.motion.step(now, target, share, false);
        self.tell_changes(now);
        self.pose(now, on)
    }

    fn pose(&self, now: Ms, on: [Option<f32>; 2]) -> Pose {
        let waiting = self.board.standing().0 == Standing::NeedsYou;
        // Slow blink: alive. Fast blink: it waits for you. Dark in quiet hours.
        let led = !self.mode.quiet && if waiting { now / 250 % 2 == 0 } else { now % 4000 < 40 };
        Pose {
            at: self.motion.at(),
            pulse_us: [
                on[0].map(|a| servo::pulse_us(Joint::Yaw, a, self.trims.yaw)),
                on[1].map(|a| servo::pulse_us(Joint::Pitch, a, self.trims.pitch)),
            ],
            led,
        }
    }

    /// Where the head should be, and with how much of its speed.
    fn target(&mut self, now: Ms) -> (Angles, f32) {
        if self.mode.still || self.mode.quiet {
            // One slow way to a tidy pose, and then nothing moves any more.
            (self.playing, self.raw_look) = (None, None);
            return (if self.mode.quiet { PARKED } else { [0.0, p::ATTITUDES_IDLE_PITCH_DEG] }, 0.2);
        }
        if self.raw_look.is_some_and(|l| now >= l.until) {
            self.raw_look = None;
        }
        let (base, share) = match self.raw_look {
            Some(l) => (l.at, l.speed),
            None => (self.attitude(), 0.4),
        };
        while let Some(m) = &mut self.playing {
            if let Some(offset) = m.data.at((now - m.since) as u32, m.mirrored) {
                return ([base[0] + offset[0], base[1] + offset[1]], m.data.speed);
            }
            if m.left == 0 {
                self.playing = None;
            } else {
                (m.left, m.since) = (m.left - 1, now);
            }
        }
        (base, share)
    }

    /// How the head rests.
    fn attitude(&self) -> Angles {
        if self.asleep.is_some() {
            return PARKED;
        }
        let pitch = match self.board.standing().0 {
            Standing::NeedsYou => p::ATTITUDES_ATTENTION_PITCH_DEG,
            Standing::Working => p::ATTITUDES_WORK_PITCH_DEG,
            Standing::Idle => p::ATTITUDES_IDLE_PITCH_DEG,
        };
        [0.0, pitch]
    }

    /// What it shows now: a short reaction, or what stands.
    fn showing(&self) -> (State, Option<Source>) {
        if let Some((state, source, _)) = &self.reaction {
            return (*state, Some(source.clone()));
        }
        let (standing, source) = self.board.standing();
        let state = match standing {
            Standing::NeedsYou => State::NeedsYou,
            Standing::Working => State::Working,
            Standing::Idle => State::Idle,
        };
        (state, source.cloned())
    }

    fn report(&self, now: Ms) -> Report {
        let (state, source) = self.showing();
        let round = |a: f32| libm::roundf(a * 10.0) / 10.0;
        Report {
            state,
            source,
            waiting: self.board.waiting(),
            asleep: self.asleep.is_some(),
            yaw: round(self.motion.at()[0]),
            pitch: round(self.motion.at()[1]),
            servos: self.motion.on(),
            mute: self.mode.mute,
            still: self.mode.still,
            quiet: self.mode.quiet,
            up_s: (now / 1000) as u32,
        }
    }

    fn tell_changes(&mut self, now: Ms) {
        let (state, source) = self.showing();
        let is = Some((state, source, self.asleep.is_some(), self.board.waiting()));
        if self.told != is {
            self.told = is;
            let report = self.report(now);
            self.emit(Event::Report(report));
        }
    }

    fn bench_tick(&mut self, now: Ms, b: Bench) -> Pose {
        let (target, share, hold) = b.target(now, self.motion.at());
        let on = self.motion.step(now, target, share, hold);
        if b.part == buho_proto::BenchPart::Touch && now >= b.told + 250 {
            self.bench = Some(Bench { told: now, ..b });
            self.emit(Event::Bench { part: b.part, value: self.touch_raw as i32 });
        }
        self.pose(now, on)
    }

    fn touched(&mut self, now: Ms, kind: TouchKind) {
        let seen = self.board.seen();
        self.emit(Event::Touch { kind, seen });
        self.after_touch(now, kind, seen);
    }

    /// Index of a display in the arrays of this module.
    const fn side(eye: Eye) -> usize {
        match eye {
            Eye::Left => 0,
            Eye::Right => 1,
        }
    }
}
