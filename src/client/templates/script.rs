use std::time::Duration;

use anyhow::anyhow;
use dioxus::signals::ReadableExt;
use serde::Deserialize;

use crate::client::settings::persistence::use_settings;
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreExt};
use crate::monkey::model::Token;
use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory, ScriptMeta};
use crate::monkey::record::script::RecordedScriptCfg;
use crate::monkey::script::composite::CompositeScriptCfg;
use crate::monkey::script::{DynScript, DynScriptCfg, ScriptCfgWrap};

fn use_recorded_script(params: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    let stored = use_settings::<AllRecordedScripts>();
    let params = RecordedScriptParameters::from_json(params);
    Ok(CompositeScriptCfg::new(
        params.delay().unwrap_or_default(),
        stored.read().cfg(params.delay().unwrap_or_default()),
    )?
    .wrap())
}

#[derive(Deserialize, Default)]
pub struct RecordedScriptParameters {
    delay: String,
}

impl RecordedScriptParameters {
    pub fn from_json(params: serde_json::Value) -> Self {
        serde_json::from_value::<Self>(params).unwrap_or_default()
    }

    pub fn delay(&self) -> anyhow::Result<Duration> {
        Ok(Duration::from_secs_f64(self.delay.parse::<f64>()? / 1000.0))
    }
}

inventory::submit! {
    ScriptFactory::new_meta("recorded",
        || { ScriptMeta::new("Recorded script", "") }, || {
        vec![
            Parameter::new(
                "delay",
                "Delay between restarts",
                ParameterSchema::duration(Duration::ZERO, Duration::from_mins(10)),
            )
        ]
    }, use_recorded_script)
}
