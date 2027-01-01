//! From "be there" to an angle every 20 ms: speed, acceleration, a shared budget for both servos, and silence when nothing moves.

use buho_params as p;

use crate::Ms;

/// Yaw, pitch.
pub type Angles = [f32; 2];

/// Lowest angle of each joint, degrees.
pub const MIN: Angles = [p::JOINTS_YAW_MIN_DEG, p::JOINTS_PITCH_MIN_DEG];
/// Highest angle of each joint, degrees.
pub const MAX: Angles = [p::JOINTS_YAW_MAX_DEG, p::JOINTS_PITCH_MAX_DEG];
/// Top speed of each joint, degrees per second.
pub const TOP: Angles = [p::MOTION_YAW_SPEED_MAX_DPS, p::MOTION_PITCH_SPEED_MAX_DPS];

const DT: f32 = p::MOTION_CONTROL_PERIOD_MS as f32 / 1000.0;
/// Largest change of speed in one period.
const DV: f32 = p::MOTION_ACCEL_MAX_DPS2 * DT;
/// Closer than this is there: a servo of this size cannot do better.
const CLOSE_DEG: f32 = 0.05;

/// Moves angles into the limits. The second value says whether one was outside.
pub fn limit(a: Angles) -> (Angles, bool) {
    let out = [a[0].clamp(MIN[0], MAX[0]), a[1].clamp(MIN[1], MAX[1])];
    (out, out != a)
}

/// Where the head is and how fast it turns.
#[derive(Clone, Debug)]
pub struct Motion {
    at: Angles,
    speed: Angles,
    on: [bool; 2],
    /// Last time this joint had something to do.
    busy: [Ms; 2],
    /// Last time a servo was switched on.
    switched: Option<Ms>,
}

impl Motion {
    /// Starts at `at`, both servos off. The servos do not say where they are, so this has to be the pose they were parked in.
    pub const fn new(at: Angles) -> Self {
        Self { at, speed: [0.0; 2], on: [false; 2], busy: [0; 2], switched: None }
    }

    /// Commanded angles now.
    pub const fn at(&self) -> Angles {
        self.at
    }

    /// Speed now, degrees per second.
    pub const fn speed(&self) -> Angles {
        self.speed
    }

    /// Whether any servo gets a signal.
    pub const fn on(&self) -> bool {
        self.on[0] || self.on[1]
    }

    /// Whether the head stands still.
    pub fn still(&self) -> bool {
        self.speed == [0.0; 2]
    }

    /// One control period. `share` is how much of the top speed to use, `hold` keeps the servos on when they are there. Returns the angle for each
    /// servo, `None` for no signal.
    pub fn step(&mut self, now: Ms, target: Angles, share: f32, hold: bool) -> [Option<f32>; 2] {
        let (target, _) = limit(target);
        for j in 0..2 {
            let to_do = hold || self.speed[j] != 0.0 || (target[j] - self.at[j]).abs() > CLOSE_DEG;
            if to_do {
                self.busy[j] = now;
                if !self.on[j] && self.switched.is_none_or(|t| now >= t + u64::from(p::MOTION_ATTACH_STAGGER_MS)) {
                    self.on[j] = true;
                    self.switched = Some(now);
                }
            } else if now >= self.busy[j] + u64::from(p::MOTION_SETTLE_OFF_MS) {
                self.on[j] = false;
            }
        }
        let mut want = [0.0; 2];
        for j in 0..2 {
            if self.on[j] {
                want[j] = approach(target[j] - self.at[j], TOP[j] * share.clamp(0.0, 1.0));
            }
        }
        let shares = want[0].abs() / TOP[0] + want[1].abs() / TOP[1];
        let scale = if shares > p::MOTION_SPEED_BUDGET { p::MOTION_SPEED_BUDGET / shares } else { 1.0 };
        for j in 0..2 {
            let before = self.speed[j].abs();
            let dv = (want[j] * scale - self.speed[j]).clamp(-DV, DV);
            self.speed[j] += dv;
            self.at[j] += self.speed[j] * DT;
            if (target[j] - self.at[j]).abs() <= CLOSE_DEG && before <= DV {
                (self.at[j], self.speed[j]) = (target[j], 0.0);
            }
            if self.at[j] < MIN[j] || self.at[j] > MAX[j] {
                (self.at[j], self.speed[j]) = (self.at[j].clamp(MIN[j], MAX[j]), 0.0);
            }
        }
        [self.on[0].then_some(self.at[0]), self.on[1].then_some(self.at[1])]
    }

    /// Lets both servos go at once, wherever they are.
    pub const fn release(&mut self) {
        self.on = [false; 2];
        self.speed = [0.0; 2];
    }
}

/// The highest speed from which the way that is left is enough to brake, counted in whole periods.
fn approach(left: f32, top: f32) -> f32 {
    let brake = 0.85 * p::MOTION_ACCEL_MAX_DPS2;
    let lead = brake * DT;
    let by_brake = libm::sqrtf(lead * lead + 2.0 * brake * left.abs()) - lead;
    by_brake.min(top).copysign(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERIOD: Ms = p::MOTION_CONTROL_PERIOD_MS as Ms;

    /// Runs a target that changes with time and checks every period against the limits.
    fn run(ms: Ms, mut target: impl FnMut(Ms) -> Angles) -> Motion {
        let mut m = Motion::new([0.0, p::ATTITUDES_SLEEP_PITCH_DEG]);
        let (mut at, mut speed) = (m.at(), m.speed());
        for now in (0..ms).step_by(PERIOD as usize) {
            m.step(now, target(now), 1.0, false);
            let share: f32 = (0..2).map(|j| m.speed()[j].abs() / TOP[j]).sum();
            assert!(share <= p::MOTION_SPEED_BUDGET + 0.02, "budget {share} at {now}");
            for j in 0..2 {
                assert!((MIN[j]..=MAX[j]).contains(&m.at()[j]));
                assert!(m.speed()[j].abs() <= TOP[j] + 0.01);
                assert!((m.at()[j] - at[j]).abs() <= TOP[j] * DT + CLOSE_DEG + 0.01, "jump of joint {j} at {now}");
                assert!((m.speed()[j] - speed[j]).abs() <= DV + 0.01, "jerk of joint {j} at {now}");
            }
            (at, speed) = (m.at(), m.speed());
        }
        m
    }

    #[test]
    fn arrives_without_a_jump_and_lets_go() {
        // What this body can reach of it: one without a yaw joint stays at zero there.
        let goal = limit([60.0, 20.0]).0;
        let m = run(3000, |_| [60.0, 20.0]);
        assert_eq!(m.at(), goal);
        assert!(m.still() && !m.on());
    }

    #[test]
    fn never_overshoots() {
        let mut m = Motion::new([0.0, 0.0]);
        for i in 0..200 {
            m.step(i * PERIOD, [45.0, -15.0], 1.0, false);
            assert!(m.at()[0] <= 45.0 + CLOSE_DEG && m.at()[1] >= -15.0 - CLOSE_DEG);
        }
    }

    #[test]
    fn stays_inside_for_impossible_and_nervous_targets() {
        run(4000, |_| [900.0, -900.0]);
        let mut x = 77u32;
        run(60_000, |_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            [(x >> 8) as f32 % 400.0 - 200.0, (x >> 16) as f32 % 200.0 - 100.0]
        });
    }

    #[test]
    fn the_second_servo_starts_later() {
        if crate::NO_YAW {
            return; // a body with one servo has no second one to hold back
        }
        let mut m = Motion::new([0.0, 0.0]);
        assert!(matches!(m.step(1000, [30.0, 20.0], 1.0, false), [Some(_), None]));
        let both = (1..20).find(|i| m.step(1000 + i * PERIOD, [30.0, 20.0], 1.0, false)[1].is_some()).unwrap_or(99);
        assert_eq!(both * PERIOD, u64::from(p::MOTION_ATTACH_STAGGER_MS).next_multiple_of(PERIOD));
    }

    #[test]
    fn only_the_joint_that_moves_gets_a_signal() {
        let mut m = Motion::new([0.0, 0.0]);
        for i in 0..50 {
            assert!(m.step(i * PERIOD, [30.0, 0.0], 1.0, false)[1].is_none());
        }
    }
}
