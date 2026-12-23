use std::collections::HashMap;
use std::time::Duration;

use dioxus::prelude::*;

use crate::client::components::Button;
use crate::client::settings::persistence::use_settings;
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreExt};
use crate::client::settings::registry::{
    ScriptSettingsRegistry, ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::scripts::ScriptSettingsView;
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreExt};
use crate::client::templates::script::RecordedScriptParameters;
use crate::monkey::Instant;
use crate::monkey::model::parameters::ScriptFactory;
use crate::monkey::record::script::{RecordedScript, RecordedScriptCfg};
use crate::monkey::script::composite::CompositeScriptCfg;
use crate::monkey::script::{DynScriptCfg, ScriptCfgWrap, start_script};
use crate::scripts::api::available_scripts;

#[component]
pub fn StartScriptProvider(children: Element) -> Element {
    let script = ScriptStartHandle::new();
    use_context_provider(move || script);
    use_effect(move || script.update_elapsed());
    #[cfg(feature = "desktop")]
    use_shortcut_on_desktop(script.restart);
    rsx! {
        {children}
    }
}

type AvailableScripts = Resource<Result<Vec<String>, HttpError>>;

#[derive(Clone, Copy)]
pub struct ScriptStartHandle {
    restart: Action<(), ()>,
    started: Signal<Option<Instant>>,
    elapsed: Signal<Duration>,
    denied: Signal<bool>,
    available: AvailableScripts,
}

impl ScriptStartHandle {
    pub fn new() -> Self {
        let denied = Signal::new(false);
        let available = use_resource(available_scripts);
        Self {
            restart: use_start_script(denied, available),
            started: Signal::new(None),
            elapsed: Signal::new(Duration::ZERO),
            denied,
            available,
        }
    }

    fn update_elapsed(mut self) {
        let running = self.restart.pending();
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

    pub fn started(&self) -> Signal<Option<Instant>> {
        self.started
    }

    pub fn elapsed(&self) -> Signal<Duration> {
        self.elapsed
    }

    pub fn running(&self) -> bool {
        self.restart.pending()
    }

    pub fn available_scripts(&self) -> AvailableScripts {
        self.available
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
    let recorded = use_settings::<AllRecordedScripts>();
    let profile = use_settings::<PersistentProfile>().inner();
    use_action(move || async move {
        let params =
            RecordedScriptParameters::from_json(registry.create_settings("recorded".to_owned()));
        let available = available().transpose()?;
        start_script(create_cfg(available, registry, recorded, params), profile()).await
    })
}

fn create_cfg(
    available: Option<Vec<String>>,
    registry: Store<ScriptSettingsRegistry>,
    recorded: Store<AllRecordedScripts>,
    params: RecordedScriptParameters,
) -> anyhow::Result<DynScriptCfg> {
    Ok(CompositeScriptCfg::new(
        params.delay()?,
        inventory::iter::<ScriptFactory>
            .into_iter()
            .filter(|s| {
                available
                    .clone()
                    .is_some_and(|scripts| scripts.contains(&s.key()))
            })
            .filter(|s| !s.has_key("recorded"))
            .filter(|s| registry.is_enabled(&s.key()))
            .filter_map(|f| registry.create_with_settings(f).ok())
            .chain(recorded_scripts(&registry, &recorded.tokens()(), &params)),
    )?
    .wrap())
}

fn recorded_scripts(
    registry: &Store<ScriptSettingsRegistry>,
    recorded: &HashMap<u64, RecordedScript>,
    params: &RecordedScriptParameters,
) -> impl Iterator<Item = DynScriptCfg> {
    recorded
        .values()
        .filter(|s| registry.is_enabled(&s.id().to_string()))
        .map(|s| {
            RecordedScriptCfg::new(
                params.delay().unwrap_or_default(),
                s.as_ref().iter().cloned(),
            )
            .wrap()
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
