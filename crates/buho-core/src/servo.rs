//! Angle to pulse.

use buho_params as p;
use buho_proto::Joint;

const MIDDLE_US: f32 = (p::SERVO_MIN_US + p::SERVO_MAX_US) as f32 / 2.0;

/// Length of the pulse for an angle, in microseconds. `trim_deg` corrects the middle; the result always stays in the servo's own range.
///
/// Which way each servo turns depends on how the Body mounts it: `[motion] yaw_sign` and `pitch_sign`.
pub fn pulse_us(joint: Joint, deg: f32, trim_deg: f32) -> u32 {
    let sign = match joint {
        Joint::Yaw => p::MOTION_YAW_SIGN,
        Joint::Pitch => p::MOTION_PITCH_SIGN,
    };
    let us = MIDDLE_US + sign * (deg + trim_deg) * p::SERVO_US_PER_DEG;
    us.clamp(p::SERVO_MIN_US as f32, p::SERVO_MAX_US as f32) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_is_the_middle_and_nothing_leaves_the_range() {
        for j in [Joint::Yaw, Joint::Pitch] {
            assert_eq!(pulse_us(j, 0.0, 0.0), 1500);
            for deg in -400..400 {
                let us = pulse_us(j, deg as f32, 20.0);
                assert!((p::SERVO_MIN_US..=p::SERVO_MAX_US).contains(&us));
            }
        }
        let quarter = pulse_us(Joint::Yaw, 45.0, 0.0).abs_diff(1500);
        assert!((499..=501).contains(&quarter));
    }
}
