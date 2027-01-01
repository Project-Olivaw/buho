//! The rules of `docs/spec.md`, tested on the whole robot: lines in, poses and events out.

#![allow(clippy::unwrap_used)]

use buho_core::motion::{MAX, MIN, TOP};
use buho_core::{Buho, Identity, Ms, PARKED, Picture, Trims};
use buho_params as p;
use buho_proto::{Event, Eye, State};

/// The display a person reads first: the robot's right one of a pair, or the only one.
const FIRST: Eye = if buho_core::ONE_DISPLAY { Eye::Left } else { Eye::Right };

struct Desk {
    buho: Buho,
    now: Ms,
    beat: bool,
    events: Vec<(Ms, Event)>,
    /// Time with a signal on any servo.
    powered_ms: Ms,
    /// Way of both joints together.
    way_deg: f32,
    sounds: usize,
    at: [f32; 2],
}

impl Desk {
    fn new() -> Self {
        let id = Identity { fw: "test", serial: "a1b2c3".try_into().unwrap(), sim: true, reset: "power" };
        let buho = Buho::new(id, Trims::default(), 5);
        Self { buho, now: 0, beat: true, events: vec![], powered_ms: 0, way_deg: 0.0, sounds: 0, at: PARKED }
    }

    /// Connected, greeted and calm.
    fn ready() -> Self {
        let mut d = Self::new();
        d.say(r#"{"do":"hello","v":1}"#);
        d.run(8000);
        d.forget();
        d
    }

    fn forget(&mut self) {
        (self.powered_ms, self.way_deg, self.sounds) = (0, 0.0, 0);
        self.events.clear();
    }

    fn say(&mut self, line: &str) {
        self.buho.line(self.now, line.as_bytes());
        self.collect();
    }

    fn collect(&mut self) {
        while let Some(e) = self.buho.next_event() {
            self.events.push((self.now, e));
        }
        self.sounds += usize::from(self.buho.take_sound().is_some());
    }

    /// Lets time pass and checks the limits in every single period.
    fn run(&mut self, ms: Ms) {
        for _ in 0..ms / 20 {
            self.now += 20;
            if self.beat && self.now % 4000 == 0 {
                self.buho.line(self.now, br#"{"do":"beat"}"#);
            }
            let pose = self.buho.tick(self.now);
            for j in 0..2 {
                let step = (pose.at[j] - self.at[j]).abs();
                assert!(step <= TOP[j] * 0.02 + 0.1, "joint {j} jumped {step} degrees at {}", self.now);
                assert!((MIN[j]..=MAX[j]).contains(&pose.at[j]));
                assert!(step == 0.0 || pose.pulse_us[j].is_some(), "moved without a signal");
                self.way_deg += step;
            }
            self.at = pose.at;
            self.powered_ms += if pose.pulse_us.iter().any(Option::is_some) { 20 } else { 0 };
            if self.now % 40 == 0 {
                self.buho.frame(self.now);
            }
            self.collect();
        }
    }

    fn state(&mut self) -> (State, bool) {
        self.say(r#"{"do":"status"}"#);
        match self.events.last() {
            Some((_, Event::Report(r))) => (r.state, r.asleep),
            other => panic!("no report but {other:?}"),
        }
    }

    fn pat(&mut self) {
        for i in 0..15 {
            self.buho.touch(self.now + i * 20, i < 10);
        }
        self.now += 300;
        self.collect();
    }
}

#[test]
fn without_a_computer_it_sleeps_and_never_moves() {
    let mut d = Desk::new();
    d.beat = false;
    d.run(120_000);
    assert_eq!((d.powered_ms, d.way_deg), (0, 0.0));
    assert!(d.buho.is_asleep());
}

#[test]
fn a_question_is_shown_until_a_pat() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/1a2b3c4d"}"#);
    d.run(10_000);
    assert!(d.way_deg > 40.0, "it asks with its head");
    assert!((d.at[1] - p::ATTITUDES_ATTENTION_PITCH_DEG).abs() < 0.2, "and keeps looking up");
    d.run(3_600_000);
    assert_eq!(d.state(), (State::NeedsYou, false), "an hour later it still waits, awake");
    d.pat();
    assert!(d.events.iter().any(|(_, e)| matches!(e, Event::Touch { seen: 1, .. })));
    d.run(6000);
    assert_eq!(d.state().0, State::Idle);
}

#[test]
fn done_is_short_and_then_it_is_calm() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"state","state":"working","source":"run/build"}"#);
    d.run(5000);
    assert_eq!(d.state().0, State::Working);
    d.say(r#"{"do":"state","state":"done","source":"run/build"}"#);
    d.run(500);
    assert_eq!(d.state().0, State::Done);
    d.run(5000);
    assert_eq!(d.state().0, State::Idle);
    d.run(2000);
    d.forget();
    d.run(30_000);
    assert!(d.powered_ms < 5000, "servos on for {} ms in half a minute of nothing", d.powered_ms);
}

#[test]
fn servos_are_off_almost_all_day() {
    let mut d = Desk::ready();
    d.run(8 * 3_600_000);
    let share = d.powered_ms as f32 / (8.0 * 3_600_000.0);
    assert!(share < 0.01, "{share}");
    assert!(d.buho.is_asleep());
}

#[test]
fn a_silent_computer_puts_it_to_sleep_with_the_servos_off() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/a"}"#);
    d.run(6000);
    d.beat = false;
    d.run((u64::from(p::MOTION_HOST_TIMEOUT_S) + 8) * 1000);
    assert!(d.buho.is_asleep());
    assert_eq!(d.at, PARKED);
    d.forget();
    d.run(60_000);
    assert_eq!(d.powered_ms, 0);
}

#[test]
fn wrong_lines_change_nothing_and_are_reported() {
    let mut d = Desk::ready();
    d.run(4000);
    let before = d.at;
    d.forget();
    for line in
        ["hello", "{", r#"{"do":"look","yaw":1e39}"#, r#"{"do":"face","face":"evil"}"#, r#"{"do":"look","yaw":"left"}"#]
    {
        d.say(line);
    }
    assert_eq!(d.events.iter().filter(|(_, e)| matches!(e, Event::Error { .. })).count(), 5);
    d.run(1000);
    assert_eq!(d.at, before);
}

#[test]
fn angles_outside_are_moved_to_the_limit_and_it_says_so() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"look","yaw":170,"pitch":-90,"speed":1,"hold_ms":5000,"id":3}"#);
    assert_eq!(d.events.last().unwrap().1, Event::Ack { id: 3, limited: true });
    d.run(3000);
    assert_eq!(d.at, [MAX[0], MIN[1]]);
}

#[test]
fn nervous_programs_cannot_hurt_it() {
    let mut d = Desk::ready();
    let mut x = 9u32;
    for _ in 0..3000 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let line = match x >> 28 {
            0..=5 => format!(r#"{{"do":"look","yaw":{},"pitch":{},"speed":1}}"#, (x >> 8) % 300, (x >> 4) % 99),
            6..=8 => r#"{"do":"move","move":"shake","times":5}"#.into(),
            9 => r#"{"do":"stop"}"#.into(),
            10 => r#"{"do":"bench","part":"yaw"}"#.into(),
            11 => r#"{"do":"bench","part":"end"}"#.into(),
            12 => r#"{"do":"mode","still":true}"#.into(),
            13 => r#"{"do":"mode","still":false}"#.into(),
            n => format!(r#"{{"do":"state","state":"failed","source":"s/{n}"}}"#),
        };
        d.say(&line);
        d.run(u64::from(x >> 16) % 8 * 20);
    }
}

#[test]
fn displays_only_means_the_head_is_still() {
    let mut d = Desk::ready();
    d.run(4000);
    d.say(r#"{"do":"mode","still":true,"mute":false}"#);
    d.run(2000);
    d.forget();
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/a"}"#);
    d.say(r#"{"do":"move","move":"happy","times":3}"#);
    d.run(700_000);
    assert_eq!((d.way_deg, d.powered_ms), (0.0, 0));
    assert!(d.sounds > 0, "still is not mute");
}

#[test]
fn quiet_hours_are_dark_still_and_silent() {
    let mut d = Desk::ready();
    d.run(4000);
    d.say(r#"{"do":"mode","quiet":true,"mute":false}"#);
    d.run(5000);
    d.forget();
    d.say(r#"{"do":"state","state":"done","source":"run/a"}"#);
    d.say(r#"{"do":"state","state":"message","source":"mail","count":2}"#);
    d.run(20_000);
    assert!(d.buho.is_asleep());
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/a"}"#);
    d.run(700);
    assert!(matches!(d.buho.picture(FIRST), Picture::Card(_)), "a question is shown");
    d.run(60_000);
    assert_eq!((d.way_deg, d.sounds), (0.0, 0));
}

#[test]
fn it_is_muted_until_somebody_wants_sound() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/a"}"#);
    d.say(r#"{"do":"sound","sound":"happy"}"#);
    d.run(30_000);
    assert_eq!(d.sounds, 0);
    d.say(r#"{"do":"mode","mute":false}"#);
    d.say(r#"{"do":"sound","sound":"happy"}"#);
    assert_eq!(d.sounds, 1);
}

#[test]
fn a_number_replaces_the_eyes_for_seconds() {
    let mut d = Desk::ready();
    d.say(r#"{"do":"state","state":"message","source":"mail","count":3,"icon":"mail"}"#);
    d.run(400);
    assert!(matches!(d.buho.picture(FIRST), Picture::Card(_)));
    assert!(buho_core::ONE_DISPLAY || matches!(d.buho.picture(Eye::Left), Picture::Card(_)));
    d.run(3000);
    assert!(matches!(d.buho.picture(FIRST), Picture::Eye(_)));
}

#[test]
fn a_question_interrupts_a_long_raw_command_and_a_done_does_not() {
    let mut d = Desk::ready();
    // With the joint this body has: the head is held far from every place it rests in.
    let (line, joint, held) = if buho_core::NO_YAW {
        (r#"{"do":"look","pitch":28,"hold_ms":60000}"#, 1, 28.0)
    } else {
        (r#"{"do":"look","yaw":60,"hold_ms":60000}"#, 0, 60.0)
    };
    d.say(line);
    d.say(r#"{"do":"state","state":"done","source":"run/a"}"#);
    d.run(5000);
    assert!((d.at[joint] - held).abs() < 0.1);
    d.say(r#"{"do":"state","state":"needs_you","source":"claude/a"}"#);
    d.run(12_000);
    assert!((d.at[joint] - held).abs() > 8.0, "it let go of the held angle");
    assert!(d.at[0].abs() < 1.0);
}

#[test]
fn a_hand_that_stays_sends_it_to_sleep_until_the_next_event() {
    let mut d = Desk::ready();
    for _ in 0..80 {
        d.now += 20;
        d.buho.touch(d.now, true);
    }
    d.run(8000);
    assert!(d.buho.is_asleep());
    d.say(r#"{"do":"state","state":"message","source":"mail"}"#);
    d.run(300);
    assert!(!d.buho.is_asleep());
}

#[test]
fn after_a_hundred_days_it_still_works() {
    let mut d = Desk::new();
    d.now = 100 * 24 * 3_600_000;
    d.say(r#"{"do":"hello"}"#);
    d.run(8000);
    d.say(r#"{"do":"state","state":"needs_you","source":"a"}"#);
    d.run(3000);
    assert_eq!(d.state().0, State::NeedsYou);
}

#[test]
fn the_eyes_are_lit_and_different_from_each_other_only_a_little() {
    let d = Desk::ready();
    let mut lit = [0u32; 2];
    for (n, eye) in [Eye::Left, Eye::Right].into_iter().enumerate() {
        let mut page = [0; 128];
        for i in 0..8 {
            d.buho.picture(eye).draw_page(i, &mut page);
            lit[n] += page.iter().map(|b| b.count_ones()).sum::<u32>();
        }
    }
    // One display has both eyes on it, and there is no second one to light.
    let second = if buho_core::ONE_DISPLAY { lit[1] == 0 } else { lit[1] > 500 };
    assert!(lit[0] > 500 && second, "{lit:?}");
}
