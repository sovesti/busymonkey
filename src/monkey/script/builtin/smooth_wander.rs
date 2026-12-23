use std::{ops::Range, time::Duration};

use anyhow::anyhow;
use dioxus::prelude::*;
use rand::{RngExt, rngs::SmallRng};
use serde::{Deserialize, Serialize};

use crate::monkey::{
    model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta}, script::command::{Command, DynScript, DynScriptCfg, MicroCommand, Script, ScriptCfg, ScriptCfgWrap},
};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Props)]
pub struct SmoothWanderCfg {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    delay: Duration,
    wanders: Option<u64>,
}

impl ScriptCfg for SmoothWanderCfg {
    fn script(&mut self) -> DynScript {
        Box::new(SmoothWanderScript::new(self.clone()))
    }

    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }
}

impl Default for SmoothWanderCfg {
    fn default() -> Self {
        Self {
            x: 200f64,
            y: 200f64,
            w: 1000f64,
            h: 1000f64,
            delay: Duration::from_secs(1),
            wanders: Some(4),
        }
    }
}

impl SmoothWanderCfg {
    fn ranges(&self) -> (Range<i32>, Range<i32>) {
        let x = self.x.ceil() as i32;
        let y = self.y.ceil() as i32;
        let w = self.w.ceil() as i32;
        let h = self.h.ceil() as i32;
        (x..x + w, y..y + h)
    }
}

#[derive(Clone)]
enum SmoothWanderPhase {
    Move,
    Click,
    Idle,
}

impl SmoothWanderPhase {
    fn next(&mut self) {
        match self {
            Self::Move => *self = Self::Click,
            Self::Click => *self = Self::Idle,
            Self::Idle => *self = Self::Move,
        }
    }
}

#[derive(Clone)]
struct SmoothWanderScript {
    cfg: SmoothWanderCfg,
    rng: SmallRng,
    phase: SmoothWanderPhase,
    wanders: Option<u64>,
}

impl SmoothWanderScript {
    fn new(cfg: SmoothWanderCfg) -> Self {
        let wanders = cfg.wanders;
        Self {
            cfg,
            rng: rand::make_rng(),
            phase: SmoothWanderPhase::Idle,
            wanders,
        }
    }
}

impl Iterator for SmoothWanderScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        let ret = match self.phase {
            SmoothWanderPhase::Move => {
                if let Some(wanders) = self.wanders {
                    if wanders == 0 {
                        return None;
                    } else {
                        self.wanders = Some(wanders - 1);
                    }
                };
                let (range_x, range_y) = self.cfg.ranges();
                let x = self.rng.random_range(range_x);
                let y = self.rng.random_range(range_y);
                println!("move to pos");
                Command::Single(MicroCommand::MoveToPosition(x, y))
            },
            SmoothWanderPhase::Click => {
                println!("click");
                Command::Single(MicroCommand::Key(enigo::Key::CapsLock, enigo::Direction::Click))
            },
            SmoothWanderPhase::Idle => {
                println!("idle");
                Command::Single(MicroCommand::Idle(self.cfg.delay))
            },
        };
        self.phase.next();
        Some(ret)
    }
}

fn get_f64_key(key: &str, value: &serde_json::Value) -> anyhow::Result<f64> {
    value
        .get(key)
        .ok_or(anyhow!("No {key} value"))?
        .as_str()
        .ok_or(anyhow!("{key} is not string"))?
        .parse::<f64>()
        .context("Value is not correct f64")
}

fn parse_cfg(value: serde_json::Value) -> anyhow::Result<SmoothWanderCfg> {
    Ok(SmoothWanderCfg {
        x: get_f64_key("x", &value)?,
        y: get_f64_key("y", &value)?,
        w: get_f64_key("w", &value)?,
        h: get_f64_key("h", &value)?,
        delay: Duration::from_secs_f64(get_f64_key("delay", &value)? / 1000f64),
        wanders: Some(4),
    })
}

fn smooth_wander(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(parse_cfg(value)?.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta("dummy",
        || { ScriptMeta::new("Smooth mouse moving", "Mindless mouse wandering in rectangular region") }, || {
        vec![
            Parameter::new(
                "x",
                "Top left corner x",
                ParameterSchema::float(0.0, 1920.0),
            ),
            Parameter::new(
                "y",
                "Top left corner y",
                ParameterSchema::float(0.0, 1080.0),
            ),
            Parameter::new(
                "w",
                "Wander area width",
                ParameterSchema::float(0.0, 1920.0),
            ),
            Parameter::new(
                "h",
                "Wander area height",
                ParameterSchema::float(0.0, 1080.0),
            ),
            Parameter::new(
                "delay",
                "Delay between wanders",
                ParameterSchema::duration(Duration::ZERO, Duration::from_secs(10)),
            ),
        ]
    }, smooth_wander)
}
