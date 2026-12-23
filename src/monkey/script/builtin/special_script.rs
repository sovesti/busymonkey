use std::time::Duration;

use crate::monkey::script::{brainless_caps_lock::BrainlessCapsLockCfg, command::{ScriptCfgWrap, DynScriptCfg}, composite::CompositeScriptCfg};
use super::smooth_wander::SmoothWanderCfg;

pub fn special_script() -> DynScriptCfg {
    Box::new(CompositeScriptCfg::new(
        Duration::from_secs(4),
        vec![
                SmoothWanderCfg::default().wrap(),
                BrainlessCapsLockCfg::default().wrap()
            ],
    ).expect("Should have scripts to compose"))
}
