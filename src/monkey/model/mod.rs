pub(crate) mod parameters;

use std::fmt::{self, Display};
use std::time::Duration;

use chrono::{DateTime, Local};
pub use enigo::{Axis, Button, Coordinate, Direction, Key, agent::Token};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RecordedToken {
    Enigo(Token),
    BrowserClick { selector: String },
}

impl RecordedToken {
    pub fn enigo(&self) -> Option<&Token> {
        match self {
            RecordedToken::Enigo(token) => Some(token),
            RecordedToken::BrowserClick { .. } => None,
        }
    }
}

impl From<Token> for RecordedToken {
    fn from(token: Token) -> Self {
        Self::Enigo(token)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimedToken {
    timestamp: Duration,
    token: RecordedToken,
    pub(crate) click_position: Option<(i32, i32)>,
}

impl TimedToken {
    pub fn new(timestamp: Duration, token: impl Into<RecordedToken>) -> Self {
        Self {
            timestamp,
            token: token.into(),
            click_position: None,
        }
    }

    pub fn token(&self) -> &RecordedToken {
        &self.token
    }

    pub fn enigo(&self) -> Option<&Token> {
        self.token().enigo()
    }

    pub fn timestamp(&self) -> Duration {
        self.timestamp
    }

    pub fn format_time(&self) -> String {
        let local: DateTime<Local> = (DateTime::UNIX_EPOCH + self.timestamp()).into();
        local.format("%H:%M:%S").to_string()
    }

    pub fn is_zero_scroll(&self) -> bool {
        matches!(self.enigo(), Some(Token::Scroll(0, _)))
    }

    pub fn is_abs_move(&self) -> bool {
        matches!(self.enigo(), Some(Token::MoveMouse(_, _, Coordinate::Abs)))
    }

    pub fn is_scroll(&self) -> bool {
        matches!(self.enigo(), Some(Token::Scroll(_, _)))
    }
}

impl Display for TimedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let token = match self.token() {
            RecordedToken::BrowserClick { selector } => {
                let selector = if selector.len() > 15 {
                    &format!("{}...", &selector[..15])
                } else {
                    selector
                };
                return write!(f, "Click {selector}");
            }
            RecordedToken::Enigo(token) => token,
        };
        match token {
            Token::Key(key, Direction::Press) => write!(f, "Press {}", key_name(key)),
            Token::Key(key, _) => write!(f, "Release {}", key_name(key)),
            Token::Button(button, Direction::Press) => write!(f, "Press {button:?} mouse button"),
            Token::Button(button, _) => write!(f, "Release {button:?} mouse button"),
            Token::MoveMouse(x, y, _) => write!(f, "Move mouse to ({x}, {y})"),
            Token::Scroll(x, axis) => format_scroll(f, x, axis),
            _ => write!(f, ""),
        }
    }
}

fn key_name(key: &Key) -> String {
    match key {
        Key::Unicode(ch) => ch.to_uppercase().collect(),
        Key::LControl => "Left Ctrl".into(),
        Key::RControl => "Right Ctrl".into(),
        Key::LShift => "Left Shift".into(),
        Key::RShift => "Right Shift".into(),
        #[cfg(feature = "desktop")]
        Key::LMenu => "Left Alt".into(),
        #[cfg(feature = "desktop")]
        Key::ModeChange => "AltGr".into(),
        Key::Meta => "Super".into(),
        Key::Return => "Enter".into(),
        Key::LeftArrow => "Left Arrow".into(),
        Key::RightArrow => "Right Arrow".into(),
        Key::UpArrow => "Up Arrow".into(),
        Key::DownArrow => "Down Arrow".into(),
        _ => format!("{key:?}"),
    }
}

fn format_scroll(f: &mut fmt::Formatter<'_>, x: &i32, axis: &Axis) -> fmt::Result {
    write!(
        f,
        "Scroll {} ticks {}",
        x.abs(),
        match (x.is_positive(), axis) {
            (false, Axis::Horizontal) => "right",
            (false, Axis::Vertical) => "up",
            (true, Axis::Horizontal) => "left",
            (true, Axis::Vertical) => "down",
        }
    )
}
