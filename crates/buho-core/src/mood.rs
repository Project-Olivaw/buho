//! How a state looks: which move, which eyes, which sound, which picture. To change the character of the robot, change this table.

use buho_proto::{Icon, MoveName, State};
use eyes_core::Expression;
use voice_core::Mood;

/// The body language of one reaction.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub(crate) play: MoveName,
    pub(crate) face: Expression,
    pub(crate) sound: Mood,
    pub(crate) icon: Icon,
    /// Show the picture although the program sent neither an icon nor a number.
    pub(crate) card_always: bool,
}

pub(crate) const fn style(state: State) -> Style {
    let (play, face, sound, icon, card_always) = match state {
        State::NeedsYou => (MoveName::Ask, Expression::Curious, Mood::Curious, Icon::Question, true),
        State::Message => (MoveName::LookUp, Expression::Curious, Mood::Greeting, Icon::Bell, true),
        State::Failed => (MoveName::Sulk, Expression::Negative, Mood::Negative, Icon::Cross, false),
        State::Done => (MoveName::Happy, Expression::Happy, Mood::Affirmative, Icon::Check, false),
        State::Working | State::Idle => (MoveName::Glance, Expression::Neutral, Mood::Chatter, Icon::Gear, false),
    };
    Style { play, face, sound, icon, card_always }
}
