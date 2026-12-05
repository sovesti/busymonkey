use crate::monkey::model::parameters::{ScriptFactory, ScriptMeta};
use crate::monkey::script::DynScript;
use crate::monkey::script::command::Command;

struct SecretScript;

impl Iterator for SecretScript {
    type Item = Command;

    fn next(&mut self) -> Option<Command> {
        None
    }
}

fn secret(value: serde_json::Value) -> anyhow::Result<DynScript> {
    Ok(Box::new(SecretScript))
}

inventory::submit! {
    ScriptFactory::new_meta(
        "secret",
        || { ScriptMeta::new("Secret script") },
        || { vec![] },
        secret
    )
}
