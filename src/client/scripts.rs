use dioxus::prelude::*;

use crate::client::settings::persistence::use_settings;
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreExt};
use crate::client::settings::registry::{
    ScriptSettingsRegistry, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::scripts::ScriptSettingsView;
use crate::monkey::profile::MonkeyProfile;
use crate::monkey::script::start_script;

#[component]
pub fn ScriptsView() -> Element {
    #[cfg(feature = "desktop")]
    use_shortcut_on_desktop(use_start_script());

    rsx! {
        ScriptSettingsView {}
        if let Some(Err(err)) = use_start_script().value() {
            p { class: "text-red", {err.to_string()} }
        }
    }
}

fn use_start_script() -> Action<(), ()> {
    let registry = use_settings::<ScriptSettingsRegistry>();
    let profile = use_settings::<PersistentProfile>().inner();
    use_action(move || start_script(registry.create_with_settings(), profile()))
}

#[cfg(feature = "desktop")]
fn toggle_script(script: &mut Action<(), ()>) {
    if script.pending() {
        script.cancel();
    } else {
        script.call();
    }
}

#[cfg(feature = "desktop")]
fn use_shortcut_on_desktop(mut script: Action<(), ()>) {
    use dioxus::desktop::tao::keyboard::ModifiersState;

    dioxus::desktop::use_global_shortcut(
        (
            KeyCode::Space,
            ModifiersState::empty() | ModifiersState::CONTROL | ModifiersState::SHIFT,
        ),
        move |st| {
            if st == dioxus::desktop::HotKeyState::Released {
                return;
            }
            toggle_script(&mut script);
        },
    )
    .unwrap();
}
