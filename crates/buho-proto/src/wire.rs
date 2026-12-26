//! How a line looks in JSON: flat objects where every field but the first is optional. The typed messages are made from these, with the checks.

use core::fmt;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A short text from a line. A text that does not fit is remembered as such, so that the answer can name the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Word<const N: usize> {
    Fits(heapless::String<N>),
    TooLong,
}

impl<const N: usize> Word<N> {
    pub(crate) fn new(text: &str) -> Self {
        heapless::String::try_from(text).map_or(Self::TooLong, Self::Fits)
    }

    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Fits(s) => Some(s),
            Self::TooLong => None,
        }
    }
}

impl<const N: usize> Serialize for Word<N> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str().unwrap_or(""))
    }
}

impl<'de, const N: usize> Deserialize<'de> for Word<N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<const N: usize>;
        impl<const N: usize> Visitor<'_> for V<N> {
            type Value = Word<N>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a text")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(Word::new(v))
            }
        }
        d.deserialize_str(V::<N>)
    }
}

macro_rules! wire {
    ($name:ident { $first:ident = $tag:literal, $($(#[$meta:meta])* $field:ident: $ty:ty),+ $(,)? }) => {
        #[derive(Clone, Debug, Serialize, Deserialize)]
        pub(crate) struct $name {
            #[serde(rename = $tag)]
            pub(crate) $first: Word<16>,
            $($(#[$meta])* #[serde(default, skip_serializing_if = "Option::is_none")] pub(crate) $field: Option<$ty>),+
        }

        impl $name {
            pub(crate) fn new(kind: &str) -> Self {
                Self { $first: Word::new(kind), $($field: None),+ }
            }
        }
    };
}

wire!(WireCommand { kind = "do",
    id: u32,
    v: u8,
    state: Word<16>,
    source: Word<40>,
    priority: Word<16>,
    count: u32,
    icon: Word<16>,
    text: Word<8>,
    ttl_s: u32,
    yaw: f32,
    pitch: f32,
    speed: f32,
    hold_ms: u32,
    face: Word<16>,
    drawing: bool,
    eye: Word<16>,
    page: u8,
    data: Word<176>,
    #[serde(rename = "move")]
    move_name: Word<16>,
    times: u8,
    sound: Word<16>,
    mute: bool,
    still: bool,
    quiet: bool,
    bright: u8,
    part: Word<16>,
    joint: Word<16>,
    deg: f32,
    save: bool,
});

wire!(WireEvent { kind = "ev",
    id: u32,
    robot: Word<16>,
    v: u8,
    fw: Word<16>,
    serial: Word<16>,
    sim: bool,
    reset: Word<16>,
    yaw_min: f32,
    yaw_max: f32,
    pitch_min: f32,
    pitch_max: f32,
    eye_left: bool,
    eye_right: bool,
    limited: bool,
    code: crate::Code,
    about: Word<16>,
    touch: Word<16>,
    seen: u8,
    state: Word<16>,
    source: Word<40>,
    waiting: u8,
    asleep: bool,
    yaw: f32,
    pitch: f32,
    servos: bool,
    mute: bool,
    still: bool,
    quiet: bool,
    up_s: u32,
    part: Word<16>,
    value: i32,
});

/// Longest text with escapes (`\/`, `\u0041`) in it. Texts without escapes have no such limit.
const ESCAPED_MAX: usize = 64;

pub(crate) fn read<'a, T: Deserialize<'a>>(line: &'a [u8]) -> Result<T, crate::Rejected> {
    let mut buf = [0u8; ESCAPED_MAX];
    serde_json_core::from_slice_escaped::<T>(line, &mut buf)
        .map(|(v, _)| v)
        .map_err(|_| crate::Rejected::new(crate::Code::BadJson, "line"))
}

pub(crate) fn write<T: Serialize>(value: &T) -> crate::Line {
    // The longest message, a page of a picture with every field at its maximum, is measured by a test.
    let mut buf = [0u8; crate::LINE_MAX];
    let n = serde_json_core::to_slice(value, &mut buf).unwrap_or(0);
    crate::Line::from_slice(&buf[..n]).unwrap_or_default()
}
