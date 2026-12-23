use std::{collections::HashMap, rc::Rc};

use anyhow::anyhow;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use serde_json as json;

use crate::client::settings::persistence::SettingsCategory;
use crate::monkey::model::parameters::ScriptFactory;
use crate::monkey::script::DynScriptCfg;

#[derive(Clone, Debug, Deserialize, Serialize, Store)]
pub struct ScriptSettingsRegistry {
    chosen: String,
    enabled: HashMap<String, bool>,
    known: HashMap<String, json::Value>,
}

#[store(pub)]
impl<Lens> Store<ScriptSettingsRegistry, Lens> {
    fn current_settings(&self) -> json::Value {
        self.known()
            .get(self.chosen().read().to_owned())
            .map(|store| store.cloned())
            .unwrap_or_default()
    }

    fn current_value<V: DeserializeOwned + Default>(&self, key: &str) -> V {
        self.current_settings()
            .as_object()
            .and_then(|obj| obj.get(key).cloned())
            .map(json::from_value)
            .and_then(Result::ok)
            .unwrap_or_default()
    }

    fn store_settings(&mut self, data: Rc<FormData>) {
        match serialize_form(data.clone()) {
            Ok(plain) => {
                self.known().insert(self.chosen().cloned(), plain);
            }
            Err(err) => error!("failed to store settings {data:?}: {err:?}"),
        }
    }

    fn create_with_settings(&self, factory: &ScriptFactory) -> anyhow::Result<DynScriptCfg> {
        factory.create_from_data(self.create_settings(factory.key()))
    }

    fn create_settings(&self, key: String) -> json::Value {
        self.known()
            .get(key)
            .map(|store| store.cloned())
            .unwrap_or_default()
    }

    fn chosen_factory(&self) -> Option<&ScriptFactory> {
        inventory::iter::<ScriptFactory>
            .into_iter()
            .find(|factory| factory.has_key(self.chosen().read().as_str()))
    }

    fn choose(&mut self, key: String) {
        if key.parse::<u64>().is_err() {
            self.chosen().set(key);
        } else {
            self.chosen().set("recorded".to_owned());
        }
    }

    fn is_enabled(&self, key: &str) -> bool {
        self.enabled().read().get(key).copied().unwrap_or(true)
    }

    fn set_enabled(&mut self, key: &str, enabled: bool) {
        self.enabled().write().insert(key.to_owned(), enabled);
    }
}

impl Default for ScriptSettingsRegistry {
    fn default() -> Self {
        Self {
            chosen: "dummy".to_owned(),
            enabled: HashMap::new(),
            known: HashMap::new(),
        }
    }
}

impl SettingsCategory for ScriptSettingsRegistry {
    fn name() -> String {
        "scripts".to_owned()
    }
}

fn serialize_form(data: Rc<FormData>) -> anyhow::Result<json::Value> {
    #[cfg(feature = "desktop")]
    {
        serialized(data)
    }
    #[cfg(any(feature = "server", feature = "web"))]
    {
        Ok(json::Value::Null)
    }
}

#[cfg(feature = "desktop")]
fn serialized(data: Rc<FormData>) -> anyhow::Result<json::Value> {
    Ok(data.parsed_values()?)
}
