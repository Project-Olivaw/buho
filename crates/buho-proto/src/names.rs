//! The words of the protocol. Each list is written once: the enum, its slug and the table for menus and documentation.

use serde::{Deserialize, Serialize};

macro_rules! words {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $slug:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($(#[$vmeta])* #[serde(rename = $slug)] $variant),+ }

        impl $name {
            /// All of them, in the order of the documentation.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The word in the protocol.
            pub const fn slug(self) -> &'static str {
                match self { $(Self::$variant => $slug),+ }
            }

            /// From the word in the protocol.
            pub fn from_slug(slug: &str) -> Option<Self> {
                match slug { $($slug => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

words! {
    /// What a program reports. The robot decides how it looks.
    State {
        /// Nothing (any more) from this source: forget it.
        Idle = "idle",
        /// Busy. Calm, for as long as it takes.
        Working = "working",
        /// Finished well. A short happy reaction.
        Done = "done",
        /// Something arrived.
        Message = "message",
        /// Finished badly.
        Failed = "failed",
        /// A person has to answer. Stays until it is resolved or patted.
        NeedsYou = "needs_you",
    }
}

words! {
    /// Decides between two sources in the same state, and whether a reaction is worth moving for.
    Priority {
        /// Eyes only, the head stays where it is.
        Low = "low",
        /// The default.
        Normal = "normal",
        /// Comes first.
        High = "high",
    }
}

words! {
    /// Small pictures. One fills the display a person reads first; a number or a short text is in the other.
    Icon {
        /// A letter.
        Mail = "mail",
        /// A speech bubble.
        Chat = "chat",
        /// A bell.
        Bell = "bell",
        /// A tick.
        Check = "check",
        /// A cross.
        Cross = "cross",
        /// A question mark.
        Question = "question",
        /// A gear.
        Gear = "gear",
        /// A clock.
        Clock = "clock",
        /// A cup: time for a break.
        Cup = "cup",
        /// Two brackets: code.
        Code = "code",
        /// A calendar page.
        Calendar = "calendar",
        /// A heart.
        Heart = "heart",
        /// A lightning bolt.
        Bolt = "bolt",
        /// Two notes: music.
        Note = "note",
    }
}

words! {
    /// Moves the robot knows by name. `buho-core` has them as data.
    MoveName {
        /// Yes.
        Nod = "nod",
        /// No.
        Shake = "shake",
        /// Looks up at the person.
        LookUp = "look_up",
        /// A small dance of joy.
        Happy = "happy",
        /// Chin down, looks away.
        Sulk = "sulk",
        /// Nods off.
        Sleep = "sleep",
        /// Wakes up and looks around.
        Wake = "wake",
        /// Tilts forward and looks closer.
        Peek = "peek",
        /// A quick look to the side and back.
        Glance = "glance",
        /// Jerks back, then looks.
        Startle = "startle",
        /// Slow look from one side to the other.
        Scan = "scan",
        /// Quick beats, like laughing.
        Giggle = "giggle",
        /// Leans into the hand.
        Purr = "purr",
        /// Asks for attention: up, one side, the other side.
        Ask = "ask",
        /// Moves to a beat.
        Groove = "groove",
        /// Lifts the chin and holds it.
        Proud = "proud",
    }
}

words! {
    /// The moods of `olivaw-voice` that make sense on a desk.
    SoundName {
        /// Joy.
        Happy = "happy",
        /// A question.
        Curious = "curious",
        /// Yes.
        Affirmative = "affirmative",
        /// No.
        Negative = "negative",
        /// Alarm.
        Alarmed = "alarmed",
        /// Thinks.
        Thinking = "thinking",
        /// Hello.
        Greeting = "greeting",
        /// Talks to itself.
        Chatter = "chatter",
    }
}

words! {
    /// A display. Left and right are the robot's own.
    Eye {
        /// The robot's left eye.
        Left = "left",
        /// The robot's right eye.
        Right = "right",
    }
}

words! {
    /// A joint.
    Joint {
        /// Turns the head. Positive looks left.
        Yaw = "yaw",
        /// Nods. Positive looks up.
        Pitch = "pitch",
    }
}

words! {
    /// What a hand on the head did.
    TouchKind {
        /// Short: "seen".
        Pat = "pat",
        /// Longer than a second: "leave me alone for a while" or whatever a program makes of it.
        Hold = "hold",
    }
}

words! {
    /// One part at a time, for building and repairing.
    BenchPart {
        /// Both servos at the middle and held there: to push the horns on.
        Centre = "centre",
        /// Turns slowly from end to end.
        Yaw = "yaw",
        /// Nods slowly from end to end.
        Pitch = "pitch",
        /// The left display shows its own side.
        EyeLeft = "eye_left",
        /// The right display shows its own side.
        EyeRight = "eye_right",
        /// Reports the reading of the touch wire.
        Touch = "touch",
        /// A greeting, also when muted.
        Buzzer = "buzzer",
        /// Back to normal.
        End = "end",
    }
}
