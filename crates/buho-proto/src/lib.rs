//! # buho-proto: what the computer and the robot say to each other
//!
//! One JSON object per line, in both directions, over the USB serial port. The computer sends a [`Command`] (`{"do":"state",...}`), the robot
//! sends an [`Event`] (`{"ev":"touch",...}`). A person can type the commands in a serial monitor and read the answers.
//!
//! The crate runs on the robot and on the computer, without allocation. The whole protocol with examples is in `docs/software/protocol.md`, and
//! every example there is a line of `fixtures/`, which all implementations are tested against.

#![cfg_attr(not(test), no_std)]

mod command;
mod error;
mod event;
mod names;
mod source;
mod wire;

pub use command::{Command, Look, MARKS, Mode, Page, Show, StateReport, decode, encode};
pub use error::{Code, Rejected};
pub use event::{Event, Info, Report, decode_event, encode_event};
pub use names::{BenchPart, Eye, Icon, Joint, MoveName, Priority, SoundName, State, TouchKind};
pub use source::{SOURCE_MAX, Source, is_source_text};

/// Version of the protocol. It goes up when an old program would misunderstand a new one; a new optional field does not change it.
pub const VERSION: u8 = 1;
/// What the robot calls itself in [`Info::robot`]. A program must check it: other robots use the same kind of USB port.
pub const ROBOT: &str = "buho";

/// Every desk robot that speaks this protocol, by the name at the start of its USB serial number and in `info`.
/// They share the mind, the firmware and this program; what differs is the body, see `crates/buho-params`.
pub const ROBOTS: [&str; 2] = [ROBOT, "vigia"];
/// Longest line in bytes, without the line end. A longer one is dropped whole.
pub const LINE_MAX: usize = 320;
/// Longest text on the displays.
pub const TEXT_MAX: usize = 5;
/// Longest time a raw command may hold the robot, in milliseconds: ten minutes.
pub const HOLD_MAX_MS: u32 = 600_000;
/// Bytes in one page of a picture: 128 columns of 8 dots.
pub const PAGE_BYTES: usize = 128;
/// Pages in one picture.
pub const PAGES: u8 = 8;

/// One line, ready to send, without the line end.
pub type Line = heapless::Vec<u8, LINE_MAX>;
/// Text on the displays.
pub type Text = heapless::String<TEXT_MAX>;
/// The slug of an expression, checked by the robot and not by the protocol: the eyes can learn new ones.
pub type FaceName = heapless::String<16>;
