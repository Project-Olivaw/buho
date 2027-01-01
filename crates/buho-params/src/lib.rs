//! # buho-params: `hardware/params.toml` as constants
//!
//! One constant for each number, named `SECTION_KEY`. Nobody types a number twice: the firmware, the simulator and the tests read these.
//! The checks below stop the build when an edit of the file makes no sense.
//!
//! The file is the one of the body the build is for (`BUHO_BODY`, see `build.rs`): B.U.H.O. by default.

#![no_std]

include!(concat!(env!("OUT_DIR"), "/params.rs"));

/// A joint that a body does not have: both of its limits are zero.
const fn absent(min: f32, max: f32) -> bool {
    min == 0.0 && max == 0.0
}

const _: () = {
    let (yaw, pitch) = ((JOINTS_YAW_MIN_DEG, JOINTS_YAW_MAX_DEG), (JOINTS_PITCH_MIN_DEG, JOINTS_PITCH_MAX_DEG));
    assert!(absent(yaw.0, yaw.1) || (yaw.0 < 0.0 && yaw.1 > 0.0), "zero yaw must be inside the yaw limits");
    assert!(absent(pitch.0, pitch.1) || (pitch.0 < 0.0 && pitch.1 > 0.0), "zero pitch must be inside the pitch limits");
    assert!(!(absent(yaw.0, yaw.1) && absent(pitch.0, pitch.1)), "a body needs one joint");
    assert!(JOINTS_YAW_MAX_DEG <= 90.0 && JOINTS_YAW_MIN_DEG >= -90.0, "an MG90S turns about 180 degrees");
    assert!(MOTION_SPEED_BUDGET >= 1.0 && MOTION_SPEED_BUDGET <= 2.0, "1 is one joint at full speed, 2 is both");
    assert!(ATTITUDES_SLEEP_PITCH_DEG >= JOINTS_PITCH_MIN_DEG, "the sleeping head must fit the pitch limits");
    assert!(ATTITUDES_ATTENTION_PITCH_DEG <= JOINTS_PITCH_MAX_DEG, "the attentive head must fit the pitch limits");
    assert!(SERVO_MIN_US < SERVO_MAX_US && SERVO_MAX_US < SERVO_PERIOD_US, "servo pulse range");
    assert!(DISPLAYS_COUNT == 1 || DISPLAYS_COUNT == 2, "one display for both eyes, or one for each");
    assert!(!ROBOT_NAME.is_empty() && ROBOT_NAME.len() <= 8, "the name and six letters must fit the serial number");
};
