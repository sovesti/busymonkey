use std::time::Duration;

use dioxus::prelude::*;
use rand::{distr::Distribution, rngs::SmallRng};
use serde::{Deserialize, Serialize};
use statrs::distribution::Poisson;

use crate::monkey::model::Axis;
use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta};
use crate::monkey::script::command::{
    Command, DynScript, DynScriptCfg, MicroCommand, ScriptCfg, ScriptCfgWrap,
};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Props)]
pub struct ScrollCfg {
    speed: f64,
}

impl ScriptCfg for ScrollCfg {
    fn script(&mut self) -> DynScript {
        Box::new(ScrollScript::new(self.clone()))
    }

    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }
}

impl Default for ScrollCfg {
    fn default() -> Self {
        Self { speed: 50.0 }
    }
}

#[derive(Clone, Copy)]
enum ScrollState {
    Up(u64),
    Down(u64),
    End,
}

use ScrollState::*;

impl ScrollState {
    fn next(&self, len: u64, stop: bool) -> Self {
        match self {
            Up(0) if stop => End,
            Up(0) => Down(len),
            Up(n) => Up(n - 1),
            Down(0) if stop => End,
            Down(0) => Up(len),
            Down(n) => Down(n - 1),
            End => End,
        }
    }

    fn token(&self) -> Option<MicroCommand> {
        match self {
            Up(_) => Some(MicroCommand::Scroll(120, Axis::Vertical)),
            Down(_) => Some(MicroCommand::Scroll(-120, Axis::Vertical)),
            End => None,
        }
    }
}

#[derive(Clone)]
struct ScrollScript {
    rng: SmallRng,
    state: ScrollState,
    distr: Poisson,
    delay: Option<Duration>,
    times: u64,
    speed: f64,
}

impl ScrollScript {
    fn new(cfg: ScrollCfg) -> Self {
        let mut rand: SmallRng = rand::make_rng();
        let distr = Poisson::new(2.0).unwrap();
        let times = distr.sample(&mut rand);
        Self {
            state: Up(0),
            times,
            delay: None,
            rng: rand::make_rng(),
            distr,
            speed: cfg.speed,
        }
    }

    fn sample(&mut self) -> u64 {
        self.distr.sample(&mut self.rng)
    }
}

impl Iterator for ScrollScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        if let Some(delay) = self.delay.take() {
            return Some(Command::Single(MicroCommand::Idle(delay)));
        }
        self.delay = Some(Duration::from_millis(self.sample() * 50));
        let cmd = self.state.token()?;
        let len = self.sample();
        self.times -= 1;
        self.state = self.state.next(len, self.times == 0);
        Some(Command::Single(cmd))
    }
}

#[derive(Deserialize)]
struct ScrollCfgRaw {
    speed: f64,
}

fn parse_cfg(value: serde_json::Value) -> anyhow::Result<ScrollCfg> {
    let raw: ScrollCfgRaw = serde_json::from_value(value)?;
    Ok(ScrollCfg { speed: raw.speed })
}

fn scroll(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(parse_cfg(value)?.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta("scroll",
        || { ScriptMeta::new("Scroll", "Scroll up and down few times") }, || {
            vec![
                Parameter::new(
                    "speed",
                    "Scrolling speed",
                    ParameterSchema::float(0.0, 100.0),
                ),
            ]
        }, scroll)
}
