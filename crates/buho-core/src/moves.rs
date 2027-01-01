//! Moves as data. A step says where the head should be, as an offset from its resting pose; [`crate::motion`] makes a smooth way of it.

use buho_proto::MoveName;

/// From this moment on: these offsets in degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// Milliseconds after the start.
    pub at_ms: u16,
    /// Positive is the robot's left.
    pub yaw: i8,
    /// Positive is up.
    pub pitch: i8,
}

/// One move.
#[derive(Clone, Copy, Debug)]
pub struct Move {
    /// The steps, in order. The last one is back at zero.
    pub steps: &'static [Step],
    /// Until the next one may start.
    pub len_ms: u16,
    /// Share of the top speed.
    pub speed: f32,
    /// Left and right may be swapped, so that it does not look the same every time.
    pub mirror: bool,
}

/// How much of a sideways step a body without a yaw joint nods.
const SIDE_AS_NOD: f32 = 0.4;

macro_rules! steps {
    ($($t:literal: $y:literal, $p:literal);+ $(;)?) => { &[$(Step { at_ms: $t, yaw: $y, pitch: $p }),+] };
}

/// The data of a move.
pub const fn get(name: MoveName) -> Move {
    let (steps, len_ms, speed, mirror): (&'static [Step], u16, f32, bool) = match name {
        MoveName::Nod => (steps![0: 0, -12; 260: 0, 5; 520: 0, -9; 780: 0, 0], 1100, 1.0, false),
        MoveName::Shake => (steps![0: 14, 0; 300: -14, 0; 680: 10, 0; 1010: -7, 0; 1270: 0, 0], 1700, 1.0, true),
        MoveName::LookUp => (steps![0: 0, 14; 1100: 0, 0], 1600, 0.7, false),
        MoveName::Happy => {
            (steps![0: 12, 8; 260: -12, 2; 560: 12, 8; 860: -8, 2; 1120: 0, 9; 1400: 0, 0], 1800, 1.0, true)
        }
        MoveName::Sulk => (steps![0: 0, -8; 500: 24, -13; 2000: 12, -9; 2600: 0, 0], 3200, 0.35, true),
        MoveName::Sleep => (steps![0: 0, -6; 900: 0, 0; 1500: 0, -11; 2600: 0, -5; 3100: 0, 0], 3800, 0.25, false),
        MoveName::Wake => (steps![0: 0, 9; 700: 22, 6; 1300: -20, 6; 2000: 0, 0], 2600, 0.7, true),
        MoveName::Peek => (steps![0: 10, -9; 900: 14, -12; 1700: 0, 0], 2200, 0.5, true),
        MoveName::Glance => (steps![0: 28, 2; 900: 0, 0], 1500, 0.8, true),
        MoveName::Startle => (steps![0: 8, 13; 900: 8, 10; 1300: 0, 0], 1700, 1.0, true),
        MoveName::Scan => (steps![0: 45, 2; 1500: -45, 2; 3300: 0, 0], 4200, 0.45, true),
        MoveName::Giggle => (steps![0: 4, 5; 160: 3, 0; 320: 4, 5; 480: 3, 0; 640: 4, 5; 800: 0, 0], 1100, 1.0, true),
        MoveName::Purr => (steps![0: 6, -7; 500: -5, -8; 1000: 6, -7; 1500: 0, 0], 1900, 0.4, true),
        MoveName::Ask => (steps![0: 0, 9; 450: 17, 9; 1000: -13, 9; 1500: 0, 0], 2000, 0.9, true),
        MoveName::Groove => {
            (steps![0: 13, -4; 460: 13, 4; 920: -13, -4; 1380: -13, 4; 1840: 13, -4; 2300: 0, 0], 2700, 0.8, true)
        }
        MoveName::Proud => (steps![0: 0, 13; 1500: 9, 14; 2100: 0, 0], 2600, 0.45, true),
    };
    Move { steps, len_ms, speed, mirror }
}

impl Move {
    /// The offsets wanted `t` milliseconds after the start, `None` when it is over.
    ///
    /// A body that cannot turn its head plays the sideways part of a move as a smaller nod, so that a shake of
    /// the head or a look around is still something to see on it.
    pub fn at(&self, t: u32, mirrored: bool) -> Option<[f32; 2]> {
        if t >= u32::from(self.len_ms) {
            return None;
        }
        let step = self.steps.iter().rev().find(|s| u32::from(s.at_ms) <= t)?;
        let sign = if mirrored && self.mirror { -1.0 } else { 1.0 };
        let (yaw, pitch) = (sign * f32::from(step.yaw), f32::from(step.pitch));
        Some(if crate::NO_YAW { [0.0, pitch + SIDE_AS_NOD * yaw] } else { [yaw, pitch] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{MAX, MIN, Motion};
    use buho_params as p;

    #[test]
    fn every_move_is_well_made() {
        for &name in MoveName::ALL {
            let m = get(name);
            assert_eq!(m.steps[0].at_ms, 0, "{name:?} starts at once");
            assert!(m.steps.windows(2).all(|w| w[0].at_ms < w[1].at_ms), "{name:?} in order");
            let last = m.steps[m.steps.len() - 1];
            assert!((last.yaw, last.pitch) == (0, 0) && last.at_ms < m.len_ms, "{name:?} comes back in time");
        }
    }

    /// Whatever joints the body has, every move is something to see on it.
    #[test]
    fn no_move_is_lost_on_any_body() {
        for &name in MoveName::ALL {
            let m = get(name);
            let offsets = || (0..u32::from(m.len_ms)).step_by(20).filter_map(|t| m.at(t, false));
            let most = offsets().map(|o| o[0].abs().max(o[1].abs())).fold(0.0, f32::max);
            assert!(most >= 4.0, "{name:?} moves the head by {most} degrees at most");
            assert!(!crate::NO_YAW || offsets().all(|o| o[0] == 0.0), "{name:?} asks for a joint that is not there");
        }
    }

    /// The servos can follow: every step gets to at least two thirds of its way before the next one, and the head is home at the end.
    #[test]
    fn the_head_keeps_up_with_every_move() {
        let period = p::MOTION_CONTROL_PERIOD_MS;
        for &name in MoveName::ALL {
            let m = get(name);
            let base = [0.0, p::ATTITUDES_IDLE_PITCH_DEG];
            let mut motion = Motion::new(base);
            // One slow turn first, so that both servos are on: the delay of the second one is tested elsewhere.
            for i in 0..20 {
                motion.step(u64::from(i * period), base, 1.0, true);
            }
            let mut from = base;
            for (i, s) in m.steps.iter().enumerate() {
                // As this body plays the step: one without a yaw joint nods its sideways part.
                let offset = m.at(u32::from(s.at_ms), false).unwrap_or([0.0, 0.0]);
                let to = [(base[0] + offset[0]).clamp(MIN[0], MAX[0]), (base[1] + offset[1]).clamp(MIN[1], MAX[1])];
                let end = m.steps.get(i + 1).map_or(m.len_ms, |n| n.at_ms);
                for t in (u32::from(s.at_ms)..u32::from(end)).step_by(period as usize) {
                    motion.step(u64::from(1000 + t), to, m.speed, true);
                }
                for j in 0..2 {
                    let (way, done) = (to[j] - from[j], motion.at()[j] - from[j]);
                    assert!(
                        way.abs() < 1.0 || done / way > 0.66,
                        "{name:?} step {i} joint {j}: {done:.1} of {way:.1} degrees"
                    );
                }
                from = motion.at();
            }
            let home = (0..2).all(|j| (motion.at()[j] - base[j]).abs() < 0.5);
            assert!(home, "{name:?} ends at {:?}", motion.at());
        }
    }
}
