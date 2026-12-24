use crate::monkey::model::parameters::{ScriptFactory, ScriptMeta};
use crate::monkey::script::DynScriptCfg;
use crate::monkey::script::command::{Command, DynScript, ScriptCfg, ScriptCfgWrap};

#[derive(Clone)]
struct WikipediaScriptCfg;

impl ScriptCfg for WikipediaScriptCfg {
    fn dyn_clone(&self) -> DynScriptCfg {
        Box::new(self.clone())
    }

    fn script(&mut self) -> DynScript {
        Box::new(WikipediaScript)
    }
}

struct WikipediaScript;

impl Iterator for WikipediaScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        None
    }
}

fn wikipedia(value: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
    Ok(WikipediaScriptCfg.wrap())
}

inventory::submit! {
    ScriptFactory::new_meta(
        "wikipedia",
        || { ScriptMeta::new("Surf Wikipedia", "Read random pages in Wikipedia") },
        || { vec![] },
        wikipedia
    )
}
