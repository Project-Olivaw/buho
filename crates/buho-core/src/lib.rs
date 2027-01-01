//! # buho-core: the mind of the robot
//!
//! Programs report states, a hand pats the head, time passes. Out come two servo angles, two pictures, a sound now and then and a few events.
//! No hardware in here and no allocation: the firmware and the simulator run exactly this code.
//!
//! | Module | Question it answers |
//! | --- | --- |
//! | [`board`] | Who reported what, and what is worth a reaction? |
//! | [`moves`] | What does a nod look like? |
//! | [`motion`] | How does the head get there without a jump, within speed, acceleration and current? |
//! | [`touch`] | Was that a pat? |
//! | [`card`] | How do an icon and a number look on two displays? |
//! | [`Buho`] | All of it together: lines in, a [`Pose`] every 20 ms, pictures on request |

#![cfg_attr(not(test), no_std)]

mod bench;
pub mod board;
mod buho;
pub mod card;
mod font;
#[allow(clippy::unreadable_literal)] // the rows are pictures
mod icons;
mod mood;
pub mod motion;
pub mod moves;
pub mod servo;
pub mod touch;

pub use buho::{Buho, Identity, PARKED, Picture, Pose, Screens, Trims};
pub use voice_core::Phrase;

/// Every expression a program can ask for.
pub const FACES: [&str; eyes_core::Expression::ALL.len()] = {
    let mut names = [""; eyes_core::Expression::ALL.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = eyes_core::Expression::ALL[i].slug();
        i += 1;
    }
    names
};

/// This body has one display for both eyes, and not one for each.
pub const ONE_DISPLAY: bool = buho_params::DISPLAYS_COUNT == 1;

/// This body has no joint that turns the head.
pub const NO_YAW: bool = motion::MAX[0] - motion::MIN[0] < 1.0;

/// Milliseconds since the robot started. 64 bits: a desk robot stays plugged in for longer than the 49 days of 32.
pub type Ms = u64;
