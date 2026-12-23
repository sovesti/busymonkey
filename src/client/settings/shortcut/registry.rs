use std::collections::HashMap;
use std::fmt::{self, Display};

use dioxus::prelude::*;

use crate::client::settings::persistence::SettingsCategory;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    ToggleScript,
    StopRecording,
    ShowStatistics,
}

impl ShortcutAction {
    pub const ALL: [Self; 3] = [
        Self::ToggleScript,
        Self::StopRecording,
        Self::ShowStatistics,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ToggleScript => "Start/Stop script",
            Self::StopRecording => "Stop recording",
            Self::ShowStatistics => "Show statistics",
        }
    }

    fn default_keys(self) -> ShortcutKeys {
        match self {
            Self::ToggleScript => {
                ShortcutKeys::new(Code::Space, Modifiers::CONTROL | Modifiers::SHIFT)
            }
            Self::StopRecording => {
                ShortcutKeys::new(Code::KeyR, Modifiers::CONTROL | Modifiers::ALT)
            }
            Self::ShowStatistics => {
                ShortcutKeys::new(Code::KeyH, Modifiers::CONTROL | Modifiers::ALT)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutKeys {
    code: Code,
    modifiers: Modifiers,
}

impl ShortcutKeys {
    pub fn new(code: Code, modifiers: Modifiers) -> Self {
        Self { code, modifiers }
    }
}

impl Display for ShortcutKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.modifiers.contains(Modifiers::CONTROL) {
            write!(f, "Ctrl + ")?;
        }
        if self.modifiers.contains(Modifiers::SHIFT) {
            write!(f, "Shift + ")?;
        }
        if self.modifiers.contains(Modifiers::ALT) {
            write!(f, "Alt + ")?;
        }
        let code = self.code.to_string();
        let key = code
            .strip_prefix("Key")
            .or(code.strip_prefix("Digit"))
            .unwrap_or(code.as_str());
        write!(f, "{key}")
    }
}

#[derive(Clone, Debug, Store, Serialize, Deserialize, Default)]
pub struct ShortcutsRegistry {
    known: HashMap<ShortcutAction, ShortcutKeys>,
}

impl SettingsCategory for ShortcutsRegistry {
    fn name() -> String {
        "shortcuts".into()
    }
}

impl ShortcutsRegistry {
    pub fn keys(&self, action: ShortcutAction) -> ShortcutKeys {
        self.known
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.default_keys())
    }

    pub fn conflict(&self, action: ShortcutAction, keys: ShortcutKeys) -> Option<ShortcutAction> {
        ShortcutAction::ALL
            .into_iter()
            .find(|other| *other != action && self.keys(*other) == keys)
    }
}

#[cfg(all(test, feature = "desktop"))]
mod tests {
    use super::*;

    #[test]
    fn shortcut_overrides_survive_reload_and_respect_defaults() {
        let mut settings = ShortcutsRegistry::default();
        for action in ShortcutAction::ALL {
            assert_eq!(settings.conflict(action, settings.keys(action)), None);
        }
        let keys = ShortcutKeys::new(Code::F8, Modifiers::ALT);
        settings.known.insert(ShortcutAction::StopRecording, keys);
        let saved = toml::to_string(&settings).unwrap();
        let loaded: ShortcutsRegistry = toml::from_str(&saved).unwrap();
        assert_eq!(loaded.keys(ShortcutAction::StopRecording), keys);
        assert_eq!(
            loaded.conflict(ShortcutAction::ShowStatistics, keys),
            Some(ShortcutAction::StopRecording)
        );
        assert_eq!(
            loaded.keys(ShortcutAction::ToggleScript).to_string(),
            "Ctrl + Shift + Space"
        );
        assert_eq!(
            loaded.keys(ShortcutAction::ShowStatistics).to_string(),
            "Ctrl + Alt + H"
        );
    }
}
