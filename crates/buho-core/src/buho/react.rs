//! Reactions, sleep, and the small signs of life in between.

use buho_params as p;
use buho_proto::{MoveName, Priority, State, TouchKind};
use eyes_core::Expression;
use voice_core::{Mood, Telemetry};

use super::{Buho, OnShow, Playing};
use crate::board::Standing;
use crate::card::{Card, number};
use crate::{Ms, mood, moves};

/// How long a picture stays before the eyes come back.
const CARD_MS: Ms = 1900;

const fn s(seconds: u32) -> Ms {
    seconds as Ms * 1000
}

impl Buho {
    /// Starts the next reaction when the last one is over. A question does not wait.
    pub(super) fn react(&mut self, now: Ms) {
        if self
            .reaction
            .as_ref()
            .is_some_and(|(state, _, until)| now >= *until || (*state != State::NeedsYou && self.board.urgent()))
        {
            self.reaction = None;
        }
        let playing_raw =
            self.playing.is_some() || self.raw_look.is_some() || self.raw_face.is_some() || self.show.is_some();
        if self.reaction.is_some() || (playing_raw && !self.board.urgent()) {
            return;
        }
        let Some(r) = self.board.take(now) else { return };
        (self.active, self.snooze) = (now, false);
        if self.mode.quiet && r.state != State::NeedsYou {
            return;
        }
        self.drop_raw();
        let look = mood::style(r.state);
        let lively = r.priority != Priority::Low && !self.mode.quiet;
        let mut face_at = now;
        if look.card_always || r.icon.is_some() || r.count.is_some() {
            face_at = now + CARD_MS;
            let icon = Card::Icon(r.icon.unwrap_or(look.icon));
            self.show = Some(OnShow {
                cards: [r.count.map(|n| Card::Text(number(n))), Some(icon)],
                drawing: false,
                until: face_at,
            });
        }
        self.face_next = Some((face_at, look.face));
        let mut until = face_at + Ms::from(look.face.duration_ms());
        if self.asleep.take().is_some() {
            self.cue(now, Expression::Neutral);
        }
        if lively {
            self.play(now, look.play, 1);
            until = until.max(now + Ms::from(moves::get(look.play).len_ms));
            self.say(look.sound);
        }
        self.reaction = Some((r.state, r.source, until));
    }

    /// Forgets everything a program asked for directly.
    pub(super) fn drop_raw(&mut self) {
        (self.playing, self.raw_look, self.show, self.face_next) = (None, None, None, None);
        if self.raw_face.take().is_some() {
            self.face_next = Some((0, Expression::Neutral));
        }
    }

    pub(super) fn play(&mut self, now: Ms, name: MoveName, times: u8) {
        let mirrored = self.rng.chance(50);
        self.playing = Some(Playing { data: moves::get(name), since: now, mirrored, left: times.saturating_sub(1) });
    }

    /// Makes a sound, if it may.
    pub(super) fn say(&mut self, mood: Mood) {
        if !self.mode.mute && !self.mode.quiet {
            self.sound = Some(voice_core::generate(mood, self.rng.next_u32(), &Telemetry::NEUTRAL));
        }
    }

    /// Something happened: stay awake, or wake up.
    pub(super) fn stir(&mut self, now: Ms) {
        (self.active, self.snooze) = (now, false);
        if self.asleep.take().is_some() {
            self.cue(now, Expression::Neutral);
        }
    }

    pub(super) fn sleep_or_wake(&mut self, now: Ms) {
        let nothing = self.reaction.is_none()
            && self.playing.is_none()
            && self.raw_look.is_none()
            && self.raw_face.is_none()
            && self.show.is_none();
        let standing = self.board.standing().0;
        let tired = self.mode.quiet || self.snooze || now >= self.active + s(p::BEHAVIOUR_DOZE_AFTER_S);
        let sleepy = self.host.is_none() || (standing == Standing::Idle && tired);
        if self.asleep.is_none() && nothing && sleepy {
            self.asleep = Some(now);
            self.cue(now, Expression::Sleep);
            self.cue(now, Expression::Sleepy);
            self.face_next = Some((now + 2500, Expression::Sleep));
            self.play(now, MoveName::Sleep, 1);
        } else if self.asleep.is_some() && self.host.is_some() && standing != Standing::Idle {
            self.stir(now);
        }
    }

    /// The computer came back, or came for the first time.
    pub(super) fn host_found(&mut self, now: Ms) {
        if !self.mode.quiet {
            self.stir(now);
            self.play(now, MoveName::Wake, 1);
            self.cue(now, Expression::Greeting);
            self.say(Mood::Greeting);
        }
        self.fidget_later(now);
    }

    /// No line for too long: forget everything, let it sleep. The computer reports again when it is back.
    pub(super) fn host_lost(&mut self, now: Ms) {
        self.host = None;
        self.board.clear(None);
        (self.reaction, self.bench) = (None, None);
        self.drop_raw();
        self.active = now;
    }

    fn fidget_later(&mut self, now: Ms) {
        let [lo, hi] = p::BEHAVIOUR_FIDGET_EVERY_S;
        self.fidget_at = now + Ms::from(self.rng.range(lo * 1000, hi * 1000));
    }

    /// Small signs of life while nothing else plays.
    pub(super) fn look_alive(&mut self, now: Ms) {
        let busy =
            self.reaction.is_some() || self.raw_face.is_some() || self.playing.is_some() || self.raw_look.is_some();
        if self.asleep.is_some() || busy {
            return;
        }
        let standing = self.board.standing().0;
        if now >= self.accent_at {
            let (face, every) = match standing {
                Standing::NeedsYou => (Some(Expression::Curious), 7000),
                Standing::Working => (Some(Expression::Focus), 9000),
                Standing::Idle => (None, 5000),
            };
            if let Some(face) = face {
                self.cue(now, face);
            }
            self.accent_at = now + every + Ms::from(self.rng.range(0, 3000));
        }
        if now >= self.fidget_at {
            if standing == Standing::Idle {
                let name = if self.rng.chance(70) { MoveName::Glance } else { MoveName::Peek };
                self.play(now, name, 1);
            }
            self.fidget_later(now);
        }
    }

    pub(super) fn after_touch(&mut self, now: Ms, kind: TouchKind, seen: u8) {
        self.reaction = None;
        self.drop_raw();
        if kind == TouchKind::Hold {
            self.snooze = true;
            return;
        }
        self.stir(now);
        let (play, face, sound) = if seen > 0 {
            (MoveName::Nod, Expression::Affirmative, Mood::Affirmative)
        } else {
            (MoveName::Purr, Expression::Love, Mood::Happy)
        };
        self.play(now, play, 1);
        self.cue(now, face);
        self.say(sound);
    }
}
