use dioxus::prelude::*;

use crate::client::components::Button;
use crate::client::settings::persistence::use_settings;
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreExt};
use crate::client::settings::registry::{
    ScriptSettingsRegistry, ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::scripts::ScriptSettingsView;
use crate::monkey::profile::MonkeyProfile;
use crate::monkey::script::start_script;
use crate::scripts::api::available_scripts;

#[component]
pub fn ScriptsView() -> Element {
    let available = use_resource(available_scripts);
    let mut access_denied = use_signal(|| false);
    let start = use_start_script(access_denied);

    #[cfg(feature = "desktop")]
    use_shortcut_on_desktop(start);

    rsx! {
        match &*available.read() {
            None => rsx! {
                p { "Loading scripts..." }
            },
            Some(Err(err)) => rsx! {
                p { class: "text-error", "{err}" }
            },
            Some(Ok(scripts)) if scripts.is_empty() => rsx! {
                p { "No scripts available for your account." }
            },
            Some(Ok(scripts)) => rsx! {
                ScriptSettingsView { available: scripts.clone() }
            },
        }
        if access_denied() {
            dialog { open: true, class: "fixed inset-0 m-auto p-4",
                p { "This script is not available for your account." }
                Button { onclick: move |_| access_denied.set(false), "OK" }
            }
        }
        if let Some(Err(err)) = start.value() {
            p { class: "text-red", {err.to_string()} }
        }
    }
}

fn use_start_script(mut access_denied: Signal<bool>) -> Action<(), ()> {
    let registry = use_settings::<ScriptSettingsRegistry>();
    let profile = use_settings::<PersistentProfile>().inner();
    use_action(move || async move {
        access_denied.set(false);
        let chosen = registry.chosen().cloned();
        let factory = registry.chosen_factory();
        let settings = registry.current_settings();
        if !available_scripts().await?.contains(&chosen) {
            access_denied.set(true);
            return Ok(());
        }
        let script = factory
            .ok_or_else(|| anyhow::anyhow!("no factory for {chosen}"))?
            .create_from_data(settings);
        start_script(script, profile()).await
    })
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
