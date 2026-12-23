use std::time::Duration;
use std::{iter, vec};

use rand::RngExt;
use rand::rngs::SmallRng;
use serde::{Deserialize, Serialize};

use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta};
use crate::monkey::model::{RecordedToken, Token};
use crate::monkey::record::text::{Segment, split_typing};
use crate::monkey::script::{Command, DynScript, DynScriptCfg, MicroCommand, Script, ScriptCfg};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecordedScript {
    id: u64,
    name: String,
    tokens: Vec<RecordedToken>,
}

impl RecordedScript {
    pub fn new(name: String, tokens: Vec<RecordedToken>) -> Self {
        Self {
            id: rand::random(),
            name,
            tokens,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl AsMut<Vec<RecordedToken>> for RecordedScript {
    fn as_mut(&mut self) -> &mut Vec<RecordedToken> {
        &mut self.tokens
    }
}

impl AsRef<Vec<RecordedToken>> for RecordedScript {
    fn as_ref(&self) -> &Vec<RecordedToken> {
        &self.tokens
    }
}

#[derive(Clone)]
pub struct RecordedScriptCfg {
    tokens: Vec<RecordedToken>,
    segments: Vec<Segment>,
    words: Vec<String>,
    delay: Duration,
}

impl RecordedScriptCfg {
    pub fn new<T: IntoIterator<Item = RecordedToken>>(delay: Duration, tokens: T) -> Self {
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        let segments = split_typing(
            &tokens
                .iter()
                .filter_map(|t| t.enigo())
                .cloned()
                .collect::<Vec<_>>(),
        );
        let words = segments
            .iter()
            .filter_map(|segment| match segment {
                Segment::Text(text) => Some(text.split_whitespace().map(str::to_owned)),
                Segment::Tokens(_) => None,
            })
            .flatten()
            .collect();
        Self {
            tokens,
            segments,
            words,
            delay,
        }
    }

    /// One pass over the recording, typed texts made of fresh words
    fn round(&self, rng: &mut SmallRng) -> Vec<Command> {
        let mut commands: Vec<Command> = vec![];
        for segment in &self.segments {
            match segment {
                Segment::Tokens(tokens) => {
                    commands.extend(tokens.iter().cloned().map(Into::into).map(to_command))
                }
                Segment::Text(text) => commands.push(Command::Text(self.compose(text, rng))),
            }
        }
        commands.push(Command::Single(MicroCommand::Idle(self.delay)));
        commands
    }

    /// Text with as many words as `like`, picked from the recording's words
    fn compose(&self, like: &str, rng: &mut SmallRng) -> String {
        let count = like.split_whitespace().count();
        let mut text = (0..count)
            .map(|_| self.words[rng.random_range(..self.words.len())].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if like.ends_with(char::is_whitespace) {
            text.push(' ');
        }
        text
    }
}

impl ScriptCfg for RecordedScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        let cfg = self.clone();
        let mut rng = rand::make_rng::<SmallRng>();
        Box::new(iter::repeat_with(move || cfg.round(&mut rng)).flatten())
    }
}

fn to_command(token: RecordedToken) -> Command {
    use RecordedToken::{BrowserClick, Enigo};
    Command::Single(match token {
        BrowserClick { selector } => MicroCommand::ClickSelector(selector),
        Enigo(Token::Key(key, direction)) => MicroCommand::Key(key, direction),
        Enigo(Token::Button(button, direction)) => MicroCommand::MouseButton(button, direction),
        Enigo(Token::MoveMouse(x, y, _)) => MicroCommand::MoveToPosition(x, y),
        Enigo(Token::Scroll(x, axis)) => MicroCommand::Scroll(x, axis),
        _ => panic!("wrong token"),
    })
}

impl IntoIterator for RecordedScript {
    type Item = RecordedToken;
    type IntoIter = vec::IntoIter<RecordedToken>;

    fn into_iter(self) -> Self::IntoIter {
        self.tokens.into_iter()
    }
}
