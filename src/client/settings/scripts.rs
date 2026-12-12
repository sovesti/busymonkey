use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_icons::lucide;

use super::persistence::{use_save_settings, use_settings};
use super::registry::ScriptSettingsRegistry;
use super::{duration, float};
use crate::client::components::{Button, ButtonVariant, Select, SelectOption, Skeleton};
use crate::client::scripts::ScriptStartHandle;
use crate::client::settings::persistence::use_save_settings_silent;
use crate::client::settings::registry::{
    ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::shortcut::registry::{
    ShortcutAction, ShortcutsRegistry, ShortcutsRegistryStoreImplExt,
};
use crate::client::templates::persistence::PersistentRecordedScript;
use crate::client::templates::preview::RecordedScriptPreview;
use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory};

#[component]
pub fn ScriptSettingsView() -> Element {
    let mut save = (
        use_save_settings::<ScriptSettingsRegistry>(),
        use_save_settings_silent::<PersistentRecordedScript>(),
    );
    let registry = use_settings::<ScriptSettingsRegistry>();
    rsx! {
        div { class: "flex flex-row min-h-0 bg-inherit justify-start gap-4",
            ScriptSelection { registry }
            SettingsForm { key: "{registry.chosen()}", save, registry }
        }
    }
}

#[component]
fn ScriptSelection(registry: Store<ScriptSettingsRegistry>) -> Element {
    let chosen = use_memo(move || Some(registry.chosen()()));
    provide_context(use_labels());
    rsx! {
        div { class: "flex flex-col w-128 min-h-0 bg-inherit gap-4",
            ScriptHint {}
            SuspenseBoundary {
                fallback: |_| rsx! {
                    Skeleton { class: "w-84 h-8" }
                },
                ErrorBoundary {
                    handle_error: |err| {
                        error!("{err:?}");
                        rsx! { "An error occured while fetching scripts" }
                    },
                    ScriptSelectionControl { registry, chosen }
                    if chosen().is_some_and(|c| c == "recorded") {
                        RecordedScriptPreview {}
                    }
                }
            }
        }
    }
}

#[component]
fn ScriptSelectionControl(
    registry: Store<ScriptSettingsRegistry>,
    chosen: Memo<Option<String>>,
) -> Element {
    let mut save = use_save_settings::<ScriptSettingsRegistry>();
    let available = use_context::<ScriptStartHandle>()
        .available_scripts()
        .suspend()?()?;
    rsx! {
        Select {
            value: Some(chosen.into()),
            disabled: !available.contains(&registry.chosen()()),
            on_value_change: move |value: Option<String>| {
                if let Some(value) = value {
                    registry.choose(value);
                }
            },
            {iter_factories(&available)}
        }
    }
}

fn use_labels() -> ReadSignal<HashMap<String, String>> {
    use_memo(|| {
        inventory::iter::<ScriptFactory>
            .into_iter()
            .map(|factory| (factory.key(), factory.label()))
            .collect()
    })
    .into()
}

fn iter_factories(available: &[String]) -> impl Iterator<Item = Result<VNode, RenderError>> {
    inventory::iter::<ScriptFactory>
        .into_iter()
        .enumerate()
        .map(move |(i, factory)| {
            rsx! {
                FactorySelectOption {
                    i,
                    name: factory.key(),
                    label: factory.label(),
                    available: available.contains(&factory.key()),
                }
            }
        })
}

#[component]
fn FactorySelectOption(i: usize, name: String, label: String, available: bool) -> Element {
    rsx! {
        SelectOption::<String> {
            index: i,
            value: name,
            text_value: label.clone(),
            disabled: !available,
            {label}
            if !available {
                lucide::Lock { size: "1rem" }
            }
        }
    }
}

#[component]
fn SettingsForm(
    save: (Action<(), ()>, Action<(), ()>),
    registry: Store<ScriptSettingsRegistry>,
) -> Element {
    rsx! {
        form {
            class: "flex flex-col w-64 bg-inherit items-start gap-4",
            onsubmit: move |evt: FormEvent| async move {
                evt.prevent_default();
                registry.store_settings(evt.data());
                save.0.call();
                save.1.call();
            },
            ScriptTitle { registry }
            ScriptParameterControls { registry }
            Button {
                variant: ButtonVariant::Solid,
                class: "self-center",
                r#type: "submit",
                "Save"
            }
        }
    }
}

#[component]
fn ScriptTitle(registry: Store<ScriptSettingsRegistry>) -> Element {
    rsx! {
        if let Some(factory) = registry.chosen_factory() {
            p { class: "text-xl", {factory.create().label()} }
        }
    }
}

#[component]
fn ScriptHint() -> Element {
    let keys = use_store(ShortcutsRegistry::default).load_or_default(ShortcutAction::ToggleScript);
    rsx! {
        if let Some(keys) = keys {
            p { class: "text-overlay2", "Hint: press {keys} to toggle script" }
        }
    }
}

#[component]
fn ScriptParameterControls(registry: ReadStore<ScriptSettingsRegistry>) -> Element {
    rsx! {
        if let Some(factory) = registry.chosen_factory() {
            for param in factory.create().iter() {
                ParameterControl { initial: registry.current_value(&param.name), param }
            }
        }
    }
}

#[component]
fn ParameterControl(param: Parameter, initial: serde_json::Value) -> Element {
    let name = &param.name;
    rsx! {
        div { class: "flex flex-col gap-1 min-w-full",
            match param.schema {
                ParameterSchema::Float(schema) => {
                    rsx! {
                        float::Control {
                            name,
                            title: param.label,
                            unit: param.unit,
                            initial,
                            schema,
                        }
                    }
                }
                ParameterSchema::Duration(schema) => {
                    rsx! {
                        duration::Control {
                            name,
                            title: param.label,
                            initial,
                            schema,
                        }
                    }
                }
            }
        }
    }
}
