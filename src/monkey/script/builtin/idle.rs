use std::time::Duration;

use dioxus::prelude::*;
use rand::{distr::Distribution, rngs::SmallRng};
use serde::{Deserialize, Serialize};
use statrs::distribution::Exp;

use crate::monkey::{
    model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta},
    script::command::{Command, DynScript, DynScriptCfg, MicroCommand, ScriptCfg, ScriptCfgWrap},
};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Props)]
pub struct IdleCfg {
    average: Duration,
}

impl ScriptCfg for IdleCfg {
    fn script(&mut self) -> DynScript {
        Box::new(IdleScript::new(self.clone()))
    }

    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }
}

impl Default for IdleCfg {
    fn default() -> Self {
        Self {
            average: Duration::from_secs(10),
        }
    }
}

#[derive(Clone)]
struct IdleScript {
    rng: SmallRng,
    waited: bool,
    distr: Exp,
}

impl IdleScript {
    fn new(cfg: IdleCfg) -> Self {
        Self {
            waited: false,
            rng: rand::make_rng(),
            distr: Exp::new(cfg.average.as_secs_f64()).unwrap(),
        }
    }
}

impl Iterator for IdleScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        if self.waited {
            None
        } else {
            self.waited = true;
            Some(Command::Single(MicroCommand::Idle(
                Duration::from_secs_f64(self.distr.sample(&mut self.rng)),
            )))
        }
    }
}

#[derive(Deserialize)]
struct IdleCfgRaw {
    average: f64,
}

fn parse_cfg(value: serde_json::Value) -> anyhow::Result<IdleCfg> {
    let raw: IdleCfgRaw = serde_json::from_value(value)?;
    Ok(IdleCfg {
        average: Duration::from_millis(raw.average as u64),
    })
}

fn idle(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(parse_cfg(value)?.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta("idle",
        || { ScriptMeta::new("Wait", "Stop and stare at the screen") }, || {
        vec![
            Parameter::new(
                "average",
                "Average waiting time",
                ParameterSchema::duration(Duration::from_secs(5), Duration::from_secs(60)),
            ),
        ]
    }, idle)
}
