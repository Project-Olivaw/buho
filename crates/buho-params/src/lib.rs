//! # buho-params: `hardware/params.toml` as constants
//!
//! One constant for each number, named `SECTION_KEY`. Nobody types a number twice: the firmware, the simulator and the tests read these.
//! The checks below stop the build when an edit of the file makes no sense.

#![no_std]

include!(concat!(env!("OUT_DIR"), "/params.rs"));

const _: () = {
    assert!(JOINTS_YAW_MIN_DEG < 0.0 && JOINTS_YAW_MAX_DEG > 0.0, "zero yaw must be inside the yaw limits");
    assert!(JOINTS_PITCH_MIN_DEG < 0.0 && JOINTS_PITCH_MAX_DEG > 0.0, "zero pitch must be inside the pitch limits");
    assert!(JOINTS_YAW_MAX_DEG <= 90.0 && JOINTS_YAW_MIN_DEG >= -90.0, "an MG90S turns about 180 degrees");
    assert!(MOTION_SPEED_BUDGET >= 1.0 && MOTION_SPEED_BUDGET <= 2.0, "1 is one joint at full speed, 2 is both");
    assert!(ATTITUDES_SLEEP_PITCH_DEG >= JOINTS_PITCH_MIN_DEG, "the sleeping head must fit the pitch limits");
    assert!(ATTITUDES_ATTENTION_PITCH_DEG <= JOINTS_PITCH_MAX_DEG, "the attentive head must fit the pitch limits");
    assert!(SERVO_MIN_US < SERVO_MAX_US && SERVO_MAX_US < SERVO_PERIOD_US, "servo pulse range");
    assert!(DISPLAYS_COUNT == 2, "the firmware drives two displays");
};
