use std::collections::HashMap;
use std::time::Duration;

use dioxus::prelude::*;

use crate::client::activity::Activity;
use crate::client::components::Button;
use crate::client::settings::persistence::use_settings;
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreExt};
use crate::client::settings::registry::{
    ScriptSettingsRegistry, ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::scripts::ScriptSettingsView;
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreExt};
use crate::client::templates::script::RecordedScriptParameters;
use crate::monkey;
use crate::monkey::Instant;
use crate::monkey::model::parameters::ScriptFactory;
use crate::monkey::model::{self, Direction, Token};
use crate::monkey::record::script::{RecordedScript, RecordedScriptCfg};
use crate::monkey::script::composite::CompositeScriptCfg;
use crate::monkey::script::{DynScriptCfg, ScriptCfgWrap, start_script};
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
        let stats = ScriptStats::default();
        Self {
            restart: use_start_script(denied, available, stats),
            stats,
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

    pub fn started_at(&self) -> Signal<Option<chrono::DateTime<chrono::Local>>> {
        self.stats.started_at
    }

    pub fn elapsed(&self) -> Signal<Duration> {
        self.stats.elapsed
    }

    pub fn running(&self) -> bool {
        self.restart.pending()
    }

    pub fn activity(&self) -> Signal<Activity> {
        self.stats.activity
    }

    pub fn available_scripts(&self) -> AvailableScripts {
        self.available
    }
}

#[derive(Clone, Copy, Default)]
struct ScriptStats {
    started: Signal<Option<Instant>>,
    elapsed: Signal<Duration>,
    started_at: Signal<Option<chrono::DateTime<chrono::Local>>>,
    activity: Signal<Activity>,
}

impl ScriptStats {
    fn begin(&mut self, cursor: (i32, i32)) {
        self.activity.set(Activity::with_cursor(cursor));
        self.started_at.set(Some(chrono::Local::now()));
        self.elapsed.set(Duration::ZERO);
        self.started.set(Some(Instant::now()));
    }

    fn update(&mut self, running: bool) {
        let start = *self.started.peek();

        if let (false, Some(start)) = (running, start) {
            self.elapsed.set(start.elapsed());
            self.started.set(None);
        }
    }

    fn token(&mut self, token: Token) {
        if let Some(started) = *self.started.peek() {
            self.activity
                .write()
                .record(started.elapsed().as_secs(), &token);
        }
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
    mut stats: ScriptStats,
) -> Action<(), ()> {
    let registry = use_settings::<ScriptSettingsRegistry>();
    let recorded = use_settings::<AllRecordedScripts>();
    let profile = use_settings::<PersistentProfile>().inner();
    use_action(move || async move {
        let params =
            RecordedScriptParameters::from_json(registry.create_settings("recorded".to_owned()));
        let available = available().transpose()?;
        start_script(
            create_cfg(available, registry, recorded, params),
            profile(),
            move |cursor| stats.begin(cursor),
        )
        .await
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

#[cfg(feature = "desktop")]
fn use_logs(mut stats: ScriptStats) {
    use super::desktop::log::Logged;
    use crate::monkey::log::LogMessage;

    let logs: Logged = use_context();
    use_future(move || {
        let mut cloned = logs.subscribe();
        async move {
            loop {
                match cloned.recv().await {
                    Ok(LogMessage::Token(token)) => stats.token(token),
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                        warn!("Activity statistics missed {count} events");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    });
}
