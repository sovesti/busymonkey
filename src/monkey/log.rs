use std::fmt::{self, Display};

pub use dioxus::logger::tracing::*;
use serde::{Deserialize, Serialize};

use crate::monkey::model::Token;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub enum LogMessage {
    Token(Token),
}

pub fn log_token(msg: Token) {
    if let Ok(raw) = serde_json::to_string(&LogMessage::Token(msg)) {
        event!(Level::TRACE, msg = raw, "next token");
    }
}
