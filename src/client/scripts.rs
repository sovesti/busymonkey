use std::time::Duration;

use dioxus::prelude::*;

use crate::client::components::Button;
use crate::client::settings::persistence::use_settings;
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreExt};
use crate::client::settings::registry::{
    ScriptSettingsRegistry, ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::scripts::ScriptSettingsView;
use crate::monkey::model::parameters::ScriptFactory;
use crate::monkey::model::{self, Direction, Token};
use crate::monkey::script::start_script;
use crate::monkey::{self, Instant};
use crate::scripts::api::available_scripts;

#[component]
pub fn StartScriptProvider(children: Element) -> Element {
    let script = ScriptStartHandle::new();
    use_context_provider(move || script);
    use_effect(move || script.update_elapsed());
    desktop! {
        use_shortcut_on_desktop(script.restart);
        use_logs(script.stats);
    }
    rsx! {
        {children}
    }
}

type AvailableScripts = Resource<Result<Vec<String>, HttpError>>;

#[derive(Clone, Copy)]
pub struct ScriptStartHandle {
    restart: Action<(), ()>,
    stats: ScriptStats,
    denied: Signal<bool>,
    available: AvailableScripts,
}

impl ScriptStartHandle {
    pub fn new() -> Self {
        let denied = Signal::new(false);
        let available = use_resource(all_available_scripts);
        Self {
            restart: use_start_script(denied, available),
            stats: ScriptStats::default(),
            denied,
            available,
        }
    }

    fn update_elapsed(mut self) {
        self.stats.update(self.restart.pending());
    }

    pub fn started(&self) -> Signal<Option<Instant>> {
        self.stats.started
    }

    pub fn elapsed(&self) -> Signal<Duration> {
        self.stats.elapsed
    }

    pub fn running(&self) -> bool {
        self.restart.pending()
    }

    pub fn available_scripts(&self) -> AvailableScripts {
        self.available
    }
}

#[derive(Clone, Copy, Default)]
struct ScriptStats {
    started: Signal<Option<Instant>>,
    elapsed: Signal<Duration>,
}

impl ScriptStats {
    fn update(&mut self, running: bool) {
        let start = *self.started.peek();

        match (running, start) {
            (true, None) => {
                self.elapsed.set(Duration::ZERO);
                self.started.set(Some(Instant::now()));
            }
            (false, Some(start)) => {
                self.elapsed.set(start.elapsed());
                self.started.set(None);
            }
            _ => {}
        }
    }

    fn token(&mut self, token: Token) {
        warn!("{token:?}");
    }
}

#[allow(unused)]
async fn all_available_scripts() -> Result<Vec<String>, HttpError> {
    Ok(inventory::iter::<ScriptFactory>
        .into_iter()
        .map(|f| f.key())
        .collect())
}

#[component]
pub fn ScriptsView() -> Element {
    let mut script = use_context::<ScriptStartHandle>();
    rsx! {
        ScriptSettingsView {}
        if *script.denied.read() {
            dialog { open: true, class: "fixed inset-0 m-auto p-4",
                p { "This script is not available for your account." }
                Button { onclick: move |_| script.denied.set(false), "OK" }
            }
        }
        if let Some(Err(err)) = script.restart.value() {
            p { class: "text-red", {err.to_string()} }
        }
    }
}

fn use_start_script(
    mut access_denied: Signal<bool>,
    available: AvailableScripts,
) -> Action<(), ()> {
    let registry = use_settings::<ScriptSettingsRegistry>();
    let profile = use_settings::<PersistentProfile>().inner();
    use_action(move || async move {
        access_denied.set(false);
        let chosen = registry.chosen().cloned();
        let factory = registry.chosen_factory();
        let settings = registry.current_settings();
        if let Some(available) = available()
            && !available?.contains(&chosen)
        {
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
pub(crate) fn use_shortcut_on_desktop(mut script: Action<(), ()>) {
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

#[cfg(feature = "desktop")]
fn use_logs(mut stats: ScriptStats) {
    use super::desktop::log::Logged;
    use crate::monkey::log::LogMessage;

    let logs: Logged = use_context();
    use_future(move || {
        let mut cloned = logs.subscribe();
        async move {
            while let Ok(msg) = cloned.recv().await {
                let LogMessage::Token(token) = msg;
                stats.token(token);
            }
        }
    });
}
