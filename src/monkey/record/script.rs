use std::time::Duration;
use std::{iter, vec};

use serde::{Deserialize, Serialize};

use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta};
use crate::monkey::model::{RecordedToken, Token};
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
    delay: Duration,
}

impl RecordedScriptCfg {
    pub fn new<T: IntoIterator<Item = RecordedToken>>(delay: Duration, tokens: T) -> Self {
        Self {
            tokens: tokens.into_iter().collect(),
            delay,
        }
    }
}

impl ScriptCfg for RecordedScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(
            self.tokens
                .clone()
                .into_iter()
                .map(to_command)
                .chain(iter::once(Command::Single(MicroCommand::Idle(self.delay))))
                .cycle(),
        )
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
