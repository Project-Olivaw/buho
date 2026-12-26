//! One part at a time, for the person with the screwdriver.

use buho_proto::{BenchPart, Eye, Text};

use crate::Ms;
use crate::card::{Card, number};
use crate::motion::{Angles, MAX, MIN};

/// Slow enough to stop a wire from tearing.
const SHARE: f32 = 0.15;
/// Time for one way from end to end.
const LEG_MS: Ms = 7000;
/// `centre` lets go after this long: a servo that pushes against something gets hot.
const CENTRE_MS: Ms = 180_000;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bench {
    pub(crate) part: BenchPart,
    pub(crate) since: Ms,
    /// Last time a reading was sent.
    pub(crate) told: Ms,
}

impl Bench {
    /// Where to turn, how fast, and whether to hold on to it.
    pub(crate) fn target(&self, now: Ms, at: Angles) -> (Angles, f32, bool) {
        let t = now - self.since;
        let ends = |j: usize| match t / LEG_MS {
            0 | 2 => MIN[j],
            1 | 3 => MAX[j],
            _ => 0.0,
        };
        match self.part {
            BenchPart::Centre => ([0.0, 0.0], SHARE, t < CENTRE_MS),
            BenchPart::Yaw => ([ends(0), 0.0], SHARE, false),
            BenchPart::Pitch => ([0.0, ends(1)], SHARE, false),
            _ => (at, SHARE, false),
        }
    }

    /// What a display shows, `None` for dark.
    pub(crate) fn card(&self, eye: Eye, raw: u32) -> Option<Card> {
        let text = |t: &str| Text::try_from(t).ok().map(Card::Text);
        match (self.part, eye) {
            (BenchPart::EyeLeft, Eye::Left) => text("LEFT"),
            (BenchPart::EyeRight, Eye::Right) => text("RIGHT"),
            (BenchPart::Centre, _) => text("0"),
            (BenchPart::Yaw, _) => text("YAW"),
            (BenchPart::Pitch, _) => text("PITCH"),
            (BenchPart::Touch, Eye::Right) => text("TOUCH"),
            (BenchPart::Touch, Eye::Left) => Some(Card::Text(number(raw))),
            _ => None,
        }
    }
}
