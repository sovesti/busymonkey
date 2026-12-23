use std::time::Duration;
use std::{iter, vec};

use dioxus::html::u;
use rand::RngExt;
use rand::rngs::SmallRng;
use serde::{Deserialize, Serialize};

use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta};
use crate::monkey::model::{RecordedToken, TimedToken, Token};
use crate::monkey::record::text::{Segment, split_typing};
use crate::monkey::script::{Command, DynScript, DynScriptCfg, MicroCommand, Script, ScriptCfg};

// #[derive(Clone, Debug, Default, Serialize, Deserialize)]
// pub struct RecordedScript {
//     id: u64,
//     name: String,
//     tokens: Vec<RecordedToken>,
// }

// impl RecordedScript {
//     pub fn new(name: String, tokens: Vec<RecordedToken>) -> Self {
//         Self {
//             id: rand::random(),
//             name,
//             tokens,
//         }
//     }

//     pub fn id(&self) -> u64 {
//         self.id
//     }

//     pub fn name(&self) -> &str {
//         &self.name
//     }
// }

// impl AsMut<Vec<RecordedToken>> for RecordedScript {
//     fn as_mut(&mut self) -> &mut Vec<RecordedToken> {
//         &mut self.tokens
//     }
// }

impl AsRef<Vec<RecordedToken>> for RecordedScriptCfg {
    fn as_ref(&self) -> &Vec<RecordedToken> {
        &self.tokens
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedScriptCfg {
    id: u64,
    name: String,
    tokens: Vec<RecordedToken>,
    cmds: Vec<Command>,
}

impl RecordedScriptCfg {
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn new<T: IntoIterator<Item = TimedToken>>(name: String, tks: T) -> Self {
        let tks = tks.into_iter().collect::<Vec<_>>();
        let mut cmds = vec![];
        let mut prev = 0usize;
        for i in 0..tks.len() - 1 {
            let diff = tks[i + 1].timestamp() - tks[i].timestamp();
            if !(tks[i].is_scroll() && tks[i + 1].is_scroll()) && diff < Duration::from_millis(100)
            {
                continue;
            }
            cmds.extend(to_commands(
                tks.get(prev..=i)
                    .unwrap()
                    .iter()
                    .map(|tt| tt.token().clone()),
            ));
            cmds.push(Command::Single(MicroCommand::Idle(diff)));
            prev = i + 1;
        }
        cmds.extend(to_commands(
            tks.get(prev..tks.len() - 1)
                .unwrap()
                .iter()
                .map(|tt| tt.token().clone()),
        ));
        Self {
            id: rand::random(),
            name,
            tokens: tks.into_iter().map(|tt| tt.token().clone()).collect(),
            cmds,
        }
    }
}

fn to_commands<T: Iterator<Item = RecordedToken>>(tokens: T) -> impl Iterator<Item = Command> {
    let segments = split_typing(
        tokens
            .filter_map(|t| t.enigo().cloned())
            .collect::<Vec<_>>()
            .as_slice(),
    );
    let words = segments
        .iter()
        .filter_map(|segment| match segment {
            Segment::Text(text) => Some(text.split_whitespace().map(str::to_owned)),
            Segment::Tokens(_) => None,
        })
        .flatten()
        .collect::<Vec<_>>();
    let mut rng = rand::make_rng::<SmallRng>();
    let mut compose = |like: &str| {
        let count = like.split_whitespace().count();
        let mut text = (0..count)
            .map(|_| words[rng.random_range(..words.len())].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if like.ends_with(char::is_whitespace) {
            text.push(' ');
        }
        text
    };
    segments
        .iter()
        .flat_map(|segment| match segment {
            Segment::Tokens(tokens) => tokens
                .into_iter()
                .map(|tok| tok_to_command(tok.clone()))
                .collect::<Vec<_>>()
                .into_iter(),
            Segment::Text(text) => vec![Command::Text(compose(text))].into_iter(),
        })
        .collect::<Vec<_>>()
        .into_iter()
}

impl ScriptCfg for RecordedScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(self.cmds.clone().into_iter())
    }
}

fn tok_to_command(token: Token) -> Command {
    Command::Single(match token {
        Token::Key(key, direction) => MicroCommand::Key(key, direction),
        Token::Button(button, direction) => MicroCommand::MouseButton(button, direction),
        Token::MoveMouse(x, y, _) => MicroCommand::MoveToPosition(x, y),
        Token::Scroll(x, axis) => MicroCommand::Scroll(x, axis),
        _ => panic!("wrong token"),
    })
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

impl IntoIterator for RecordedScriptCfg {
    type Item = RecordedToken;
    type IntoIter = vec::IntoIter<RecordedToken>;

    fn into_iter(self) -> Self::IntoIter {
        self.tokens.into_iter()
    }
}
