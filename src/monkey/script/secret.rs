use crate::monkey::model::parameters::{ScriptFactory, ScriptMeta};
use crate::monkey::script::DynScriptCfg;
use crate::monkey::script::command::{Command, DynScript, ScriptCfg, ScriptCfgWrap};

#[derive(Clone)]
struct SecretScriptCfg;

impl ScriptCfg for SecretScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(SecretScript)
    }
}

struct SecretScript;

impl Iterator for SecretScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        None
    }
}

fn secret(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(SecretScriptCfg.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta(
        "secret",
        || { ScriptMeta::new("Secret script", "Some cool secret mouse movements") },
        || { vec![] },
        secret
    )
}
