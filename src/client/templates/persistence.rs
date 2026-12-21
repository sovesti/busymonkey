use std::collections::HashMap;
use std::time::Duration;
use std::vec;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::client::settings::persistence::SettingsCategory;
use crate::monkey::model::Token;
use crate::monkey::record::script::{RecordedScript, RecordedScriptCfg};
use crate::monkey::script::composite::CompositeScriptCfg;
use crate::monkey::script::{ScriptCfg, ScriptCfgWrap};

#[derive(Clone, Debug, Default, Serialize, Deserialize, Store)]
pub struct AllRecordedScripts {
    #[serde(with = "serialize_map")]
    tokens: HashMap<u64, RecordedScript>,
}

impl AllRecordedScripts {
    pub fn cfg(&self, delay: Duration) -> anyhow::Result<impl ScriptCfg + use<>> {
        CompositeScriptCfg::new(
            delay,
            self.tokens
                .values()
                .map(|s| RecordedScriptCfg::new(delay, s.as_ref().iter().cloned()).wrap()),
        )
    }
}

impl SettingsCategory for AllRecordedScripts {
    fn name() -> String {
        "recorded".to_owned()
    }
}

#[store(pub)]
impl<Lens> Store<AllRecordedScripts, Lens> {
    fn remove(&mut self, id: u64, i: usize) {
        if let Some(mut store) = self.tokens().get(id) {
            store.write().as_mut().remove(i);
        }
    }

    fn create(&mut self, script: RecordedScript) {
        self.tokens().insert(script.id(), script);
    }
}

mod serialize_map {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::{collections::HashMap, iter::FromIterator};

    use crate::monkey::record::script::RecordedScript;

    pub fn serialize<'a, S: Serializer>(
        target: &HashMap<u64, RecordedScript>,
        ser: S,
    ) -> Result<S::Ok, S::Error> {
        let mut container = target.into_iter().collect::<Vec<_>>();
        container.sort_by_key(|(id, _)| **id);
        Serialize::serialize(&container, ser)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        des: D,
    ) -> Result<HashMap<u64, RecordedScript>, D::Error> {
        let container: Vec<_> = Deserialize::deserialize(des)?;
        Ok(container
            .into_iter()
            .map(|s: RecordedScript| (s.id(), s))
            .collect())
    }
}
