use std::time::Duration;

use enigo::{Direction, Key};

use crate::monkey::script::{Command, MicroCommand, command::{DynScript, ScriptCfg}};

#[derive(Clone, Copy)]
pub struct BrainlessCapsLockCfg {
    delay: Duration,
    clicks: Option<u64>,
}

impl Default for BrainlessCapsLockCfg {
    fn default() -> Self {
        Self { delay: Duration::from_secs(1), clicks: Some(4) }
    }
}

impl ScriptCfg for BrainlessCapsLockCfg {
    fn dyn_clone(&self) -> super::command::DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(BrainlessCapsLockScript { cfg: *self, click: false, clicks: self.clicks })
    }
}

#[derive(Clone)]
pub struct BrainlessCapsLockScript {
    cfg: BrainlessCapsLockCfg,
    click: bool,
    clicks: Option<u64>,
}

impl Iterator for BrainlessCapsLockScript {
    type Item = Command;

    fn next(&mut self) -> Option<Self::Item> {
        self.click = !self.click;
        if self.click {
            if let Some(clicks) = self.clicks {
                if clicks == 0 {
                    return None;
                }
                self.clicks = Some(clicks - 1);
            };
            Some(Command::Single(MicroCommand::Key(Key::CapsLock, Direction::Click)))
        } else {
            Some(Command::Single(MicroCommand::Idle(self.cfg.delay)))
        }
    }
}
