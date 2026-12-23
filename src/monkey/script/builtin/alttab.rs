use std::time::Duration;

use dioxus::prelude::*;
use rand::{distr::Distribution, rngs::SmallRng};
use serde::{Deserialize, Serialize};
use statrs::distribution::{Exp, Poisson};

use crate::monkey::{
    self,
    model::{
        Direction, Key,
        parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta},
    },
    script::command::{Command, DynScript, DynScriptCfg, MicroCommand, ScriptCfg, ScriptCfgWrap},
};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Props)]
pub struct AltTabCfg {}

impl ScriptCfg for AltTabCfg {
    fn script(&mut self) -> DynScript {
        Box::new(AltTabScript::new(self.clone()))
    }

    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }
}

impl Default for AltTabCfg {
    fn default() -> Self {
        Self {}
    }
}

#[derive(Clone, Copy)]
enum AltTabState {
    Alt,
    Tab,
    Wait,
    Bat,
    Tla,
    End,
}

use AltTabState::*;

impl AltTabState {
    fn next(&self) -> Self {
        match self {
            Alt => Tab,
            Tab => Wait,
            Wait => Bat,
            Bat => Tla,
            Tla => End,
            End => End,
        }
    }

    fn token(&self, delay: Duration) -> Option<MicroCommand> {
        match self {
            Alt => Some(MicroCommand::Key(Key::Alt, Direction::Press)),
            Tab => Some(MicroCommand::Key(Key::Tab, Direction::Press)),
            Wait => Some(MicroCommand::Idle(delay)),
            Bat => Some(MicroCommand::Key(Key::Tab, Direction::Release)),
            Tla => Some(MicroCommand::Key(Key::Alt, Direction::Release)),
            End => None,
        }
    }
}

#[derive(Clone)]
struct AltTabScript {
    rng: SmallRng,
    state: AltTabState,
    distr: Exp,
    times: u64,
}

impl AltTabScript {
    fn new(cfg: AltTabCfg) -> Self {
        let mut rand: SmallRng = rand::make_rng();
        let distr = Poisson::new(2.0).unwrap();
        let times = distr.sample(&mut rand);
        Self {
            state: AltTabState::Alt,
            times,
            rng: rand::make_rng(),
            distr: Exp::new(100.0).unwrap(),
        }
    }
}

impl Iterator for AltTabScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        let cmd = self.state.token(Duration::from_millis(
            self.distr.sample(&mut self.rng) as u64
        ))?;
        self.state = self.state.next();
        Some(Command::Single(cmd))
    }
}

fn alttab(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(AltTabCfg {}.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta("alttab",
        || { ScriptMeta::new("Change window", "Alt+Tab in hurry like you are busy") }, || { vec![] }, alttab)
}
