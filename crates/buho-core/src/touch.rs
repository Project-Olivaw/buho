//! From the raw reading of a wire to a pat on the head.

use buho_proto::TouchKind;

use crate::Ms;

const PAT_MIN_MS: Ms = 60;
const HOLD_MS: Ms = 1000;
/// Readings that make the first zero.
const LEARN: u16 = 25;

/// Decides whether a hand is there. The zero follows slow changes (heat, a new place on the desk) and ignores fast ones.
#[derive(Clone, Debug, Default)]
pub struct Sense {
    zero: f32,
    seen: u16,
    down: bool,
}

impl Sense {
    /// How much more than zero is a hand, as a share. [design], checked with `buho bench touch`.
    const ON: f32 = 0.18;
    const OFF: f32 = 0.09;

    /// One reading, 50 times a second. Bigger is more hand. Returns whether a hand is there.
    pub fn feed(&mut self, raw: u32) -> bool {
        let raw = raw as f32;
        if self.seen < LEARN {
            self.zero += (raw - self.zero) / f32::from(self.seen + 1);
            self.seen += 1;
            return false;
        }
        let over = (raw - self.zero) / self.zero.max(1.0);
        self.down = over > if self.down { Self::OFF } else { Self::ON };
        // Down as well, but slowly: a cup left on the head is a new zero after some minutes, not an endless pat.
        let follow = if self.down { 0.0002 } else { 0.01 };
        self.zero += (raw - self.zero) * follow;
        self.down
    }

    /// The learned zero.
    pub const fn zero(&self) -> f32 {
        self.zero
    }
}

/// Makes gestures from "hand there" and "hand gone".
#[derive(Clone, Debug, Default)]
pub struct Gesture {
    since: Option<Ms>,
    told: bool,
}

impl Gesture {
    /// Feeds one reading.
    pub fn feed(&mut self, now: Ms, down: bool) -> Option<TouchKind> {
        match (self.since, down) {
            (None, true) => {
                (self.since, self.told) = (Some(now), false);
                None
            }
            (Some(t), true) if !self.told && now >= t + HOLD_MS => {
                self.told = true;
                Some(TouchKind::Hold)
            }
            (Some(t), false) => {
                self.since = None;
                (!self.told && now >= t + PAT_MIN_MS).then_some(TouchKind::Pat)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gestures(presses: &[(Ms, Ms)], end: Ms) -> Vec<TouchKind> {
        let mut g = Gesture::default();
        (0..end).step_by(20).filter_map(|t| g.feed(t, presses.iter().any(|(a, b)| (*a..*b).contains(&t)))).collect()
    }

    #[test]
    fn pat_hold_and_noise() {
        assert_eq!(gestures(&[(100, 400)], 2000), [TouchKind::Pat]);
        assert_eq!(gestures(&[(100, 3000)], 5000), [TouchKind::Hold]);
        assert_eq!(gestures(&[(100, 140)], 2000), []);
        assert_eq!(gestures(&[(100, 400), (700, 900)], 2000), [TouchKind::Pat, TouchKind::Pat]);
    }

    #[test]
    fn a_hand_is_seen_and_slow_drift_is_not() {
        let mut s = Sense::default();
        for i in 0..5000u32 {
            assert!(!s.feed(400 + i / 25 + i % 7), "drift at {i}");
        }
        let zero = s.zero();
        assert!(s.feed((zero * 1.4) as u32));
        assert!(!s.feed(zero as u32));
    }

    #[test]
    fn a_button_that_never_charges_is_a_hand() {
        let mut s = Sense::default();
        for _ in 0..100 {
            s.feed(300);
        }
        assert!(s.feed(5000));
    }

    #[test]
    fn a_cup_on_the_head_is_forgotten() {
        let mut s = Sense::default();
        for _ in 0..100 {
            s.feed(400);
        }
        let left = (0..50 * 60 * 5).any(|_| !s.feed(520));
        assert!(left, "still a hand after five minutes");
    }
}
