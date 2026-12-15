use std::time::Duration;

use anyhow::ensure;
use rand::{RngExt, rngs::SmallRng};

use crate::monkey::script::{Command, MicroCommand, command::{DynScript, DynScriptCfg, Script, ScriptCfg}};

pub struct CompositeScriptCfg {
    cfgs: Vec<DynScriptCfg>,
    delay: Duration,
    rng: SmallRng,
}

impl CompositeScriptCfg {
    pub fn new<T: IntoIterator<Item = DynScriptCfg>>(delay: Duration, iter: T) -> anyhow::Result<Self> {
        let cfgs = iter.into_iter().collect::<Vec<_>>();
        ensure!(cfgs.len() > 0, "Cannot compose zero scripts");
        Ok(Self { cfgs, delay, rng: rand::make_rng() })
    }
}

impl Clone for CompositeScriptCfg {
    fn clone(&self) -> Self {
        Self { 
            cfgs: self.cfgs.iter().map(|cfg| cfg.dyn_clone()).collect(),
            delay: self.delay.clone(),
            rng: self.rng.clone()
        }
    }
}

impl CompositeScriptCfg {
    fn next(&mut self) -> DynScript {
        let ind = self.rng.random_range(..self.cfgs.len()); 
        self
            .cfgs
            .get_mut(ind)
            .expect("Range should fit")
            .script()
    }
}

impl ScriptCfg for CompositeScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(CompositeScript {
            cfg: self.clone(),
            active: None,
        })
    }
}

pub struct CompositeScript {
    cfg: CompositeScriptCfg,
    active: Option<DynScript>,
}

impl CompositeScript {
    fn delay(&mut self) -> Command {
        self.active = Some(self.cfg.next());
        Command::Single(MicroCommand::Idle(self.cfg.delay))
    }
}

impl Iterator for CompositeScript {
    type Item = Command;

    fn next(&mut self) -> Option<Self::Item> {
        Some(match &mut self.active {
            Some(ds) => {
                if let Some(cmd) = ds.next() {
                    println!("Script not ended");
                    cmd
                } else {
                    println!("Script ended");
                    self.delay()
                }
            },
            None => {
                println!("No script");
                self.delay()
            },
        })
    }
}
