//! What the displays show.

use buho_params as p;
use buho_proto::Eye;
use eyes_core::{Animator, Cue, Expression, Layout, Scene, Telemetry};

use super::{Buho, Screens};
use crate::Ms;
use crate::card::{Card, PageData};
use crate::motion::TOP;

/// The picture of one display, ready to be drawn page by page, also in another task.
#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Picture {
    /// Nothing.
    Dark,
    /// An eye.
    Eye(Scene),
    /// An icon or a text.
    Card(Card),
    /// Sent by a program.
    Drawing([PageData; 8]),
}

impl Picture {
    /// Draws page `page`, 0 to 7.
    pub fn draw_page(&self, page: u8, out: &mut PageData) {
        match self {
            Self::Dark => out.fill(0),
            Self::Eye(scene) => scene.draw_page(page, out),
            Self::Card(card) => card.draw_page(page, out),
            Self::Drawing(pages) => *out = pages.get(usize::from(page)).copied().unwrap_or([0; 128]),
        }
    }
}

/// The eyes count time in 32 bits, which is 49 days. Long before that they get a new start.
const EYES_RESTART_MS: Ms = 1 << 30;

impl Buho {
    /// Plays an expression, or changes the one it rests in.
    pub(super) fn cue(&mut self, now: Ms, expression: Expression) {
        let seed = self.rng.next_u32();
        self.animator.cue((now - self.eyes_since) as u32, Cue { expression, seed });
    }

    /// Moves the eyes on. Call it once for each picture, about 25 times a second.
    pub fn frame(&mut self, now: Ms) {
        if now >= self.eyes_since + EYES_RESTART_MS {
            let rest = self.animator.rest();
            self.eyes_since = now;
            self.animator = Animator::new(self.rng.next_u32());
            self.cue(now, rest);
        }
        if let Some((at, face)) = self.face_next
            && now >= at
        {
            self.face_next = None;
            self.cue(now, face);
        }
        if self.show.as_ref().is_some_and(|s| now >= s.until) {
            self.show = None;
        }
        if let Some((face, until)) = self.raw_face {
            if now >= until {
                self.raw_face = None;
                self.cue(now, Expression::Neutral);
            } else if self.animator.expression() != face {
                self.cue(now, face); // short expressions start again until the time is over
            }
        }
        let turn = self.motion.speed()[0] / TOP[0] * 1000.0;
        self.animator.set_telemetry(Telemetry { turn_permille: turn as i16, ..Telemetry::NEUTRAL });
        self.face = self.animator.tick((now - self.eyes_since) as u32);
    }

    /// The picture for one display, after [`Buho::frame`].
    pub fn picture(&self, eye: Eye) -> Picture {
        let side = Self::side(eye);
        if crate::ONE_DISPLAY && side == 1 {
            return Picture::Dark; // the one display is the left one
        }
        if let Some(b) = &self.bench {
            return b.card(eye, self.touch_raw).map_or(Picture::Dark, Picture::Card);
        }
        if let Some(show) = &self.show {
            if show.drawing {
                return Picture::Drawing(self.drawing[side]);
            }
            if let Some(card) = &show.cards[side] {
                return Picture::Card(card.clone());
            }
        }
        if crate::ONE_DISPLAY {
            return Picture::Eye(Scene::new(&self.face, &Layout::SINGLE, 0));
        }
        // Display 0 of a pair is the one on the viewer's left: the robot's right eye.
        Picture::Eye(Scene::new(&self.face, &Layout::PAIR, 1 - side))
    }

    /// Light of the displays.
    pub fn screens(&self, now: Ms) -> Screens {
        let long_asleep = self.asleep.is_some_and(|t| now >= t + Ms::from(p::BEHAVIOUR_SCREEN_OFF_AFTER_S) * 1000);
        let percent = if self.mode.quiet { p::BEHAVIOUR_BRIGHT_QUIET_PERCENT } else { u32::from(self.mode.bright) };
        let percent = if self.asleep.is_some() { percent / 3 } else { percent };
        Screens { on: self.bench.is_some() || !long_asleep, contrast: (percent * 255 / 100).max(1) as u8 }
    }
}
