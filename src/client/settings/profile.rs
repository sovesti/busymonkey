use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::client::settings::persistence::SettingsCategory;
use crate::monkey::profile::{CalculateUserProfile, MonkeyProfile};

#[derive(Clone, Debug, Serialize, Deserialize, Default, Store)]
pub struct PersistentProfile {
    inner: MonkeyProfile,
}

#[store(pub)]
impl<Lens> Store<PersistentProfile, Lens> {
    fn record(&mut self, fresh: &impl CalculateUserProfile) {
        self.inner().write().calculate_user_profile(fresh)
    }
}

impl SettingsCategory for PersistentProfile {
    fn name() -> String {
        "profile".to_owned()
    }
}
