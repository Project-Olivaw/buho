//! Why a line was refused.

use core::fmt;

use serde::{Deserialize, Serialize};

/// Kind of mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// Not a JSON object, or a field of the wrong type.
    BadJson,
    /// The word after `do` is unknown: a newer program, or a typing mistake.
    UnknownCommand,
    /// A field is missing.
    MissingField,
    /// A field has an impossible value.
    BadValue,
    /// Longer than [`crate::LINE_MAX`].
    TooLong,
    /// This robot has no such part, or it does not answer.
    NotThere,
    /// Not now: bench mode is on.
    Busy,
}

/// A refused line: nothing of it was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rejected {
    /// Kind of mistake.
    pub code: Code,
    /// The field it is about.
    pub about: &'static str,
    /// The `id` of the line, when it could be read.
    pub id: Option<u32>,
}

impl Rejected {
    /// A mistake in one field.
    pub const fn new(code: Code, about: &'static str) -> Self {
        Self { code, about, id: None }
    }

    /// Adds the `id` of the line.
    #[must_use]
    pub const fn with_id(mut self, id: Option<u32>) -> Self {
        self.id = id;
        self
    }
}

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.code {
            Code::BadJson => "not a JSON object of the protocol",
            Code::UnknownCommand => "unknown command",
            Code::MissingField => "missing field",
            Code::BadValue => "impossible value",
            Code::TooLong => "line too long",
            Code::NotThere => "no such part",
            Code::Busy => "bench mode is on",
        };
        write!(f, "{what}: {}", self.about)
    }
}

impl core::error::Error for Rejected {}
