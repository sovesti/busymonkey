use crate::monkey::model::parameters::{ScriptFactory, ScriptMeta};
use crate::monkey::script::DynScriptCfg;
use crate::monkey::script::command::{Command, DynScript, ScriptCfg, ScriptCfgWrap};

#[derive(Clone)]
struct GmailScriptCfg;

impl ScriptCfg for GmailScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(GmailScript)
    }
}

struct GmailScript;

impl Iterator for GmailScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        None
    }
}

fn gmail(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(GmailScriptCfg.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta(
        "gmail",
        || { ScriptMeta::new("Compose letter in Gmail", "Open Gmail and write a business letter") },
        || { vec![] },
        gmail
    )
}
