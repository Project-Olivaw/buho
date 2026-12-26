//! Who reports something.

use crate::{Code, Rejected};

/// Longest name of a source.
pub const SOURCE_MAX: usize = 40;

/// The name of whoever reports: `claude/1a2b3c4d`, `mail`, `run/build`.
///
/// Only `a-z 0-9 . _ - /`, no spaces and no capitals. That is on purpose: a source says *who*, and there is no comfortable way to put a subject, a
/// sender or a prompt into it. The part before the first `/` is the program; its cooldown is shared by everything behind it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Source(heapless::String<SOURCE_MAX>);

/// Whether a text may be a source.
pub fn is_source_text(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= SOURCE_MAX
        && text.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-' | b'/'))
}

impl Source {
    /// Checks a name.
    pub fn new(text: &str) -> Result<Self, Rejected> {
        if !is_source_text(text) {
            return Err(Rejected::new(Code::BadValue, "source"));
        }
        heapless::String::try_from(text).map(Self).map_err(|_| Rejected::new(Code::BadValue, "source"))
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The program: everything before the first `/`.
    pub fn program(&self) -> &str {
        self.0.split('/').next().unwrap_or("")
    }

    /// Whether this source is meant by `pattern`: the same name, or everything below it when the pattern ends with `/`.
    pub fn matches(&self, pattern: &Self) -> bool {
        self == pattern
            || (pattern.0.ends_with('/')
                && (self.0.starts_with(pattern.0.as_str()) || self.0.as_str() == pattern.0.trim_end_matches('/')))
    }
}
