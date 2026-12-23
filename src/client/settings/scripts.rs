use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_icons::lucide::{self, Book, BookUser, Check, CircleCheck, Library, PencilLine};
use dioxus_primitives::checkbox::CheckboxState;

use super::persistence::{use_save_settings, use_settings};
use super::registry::ScriptSettingsRegistry;
use super::{duration, float};
use crate::client::components::{
    Button, ButtonSize, ButtonVariant, Checkbox, Item, ItemActions, ItemContent, ItemDescription,
    ItemMedia, ItemMediaVariant, ItemSize, ItemTitle, ItemVariant, Select, SelectOption, Skeleton,
    TabContent, TabList, TabTrigger, Tabs,
};
use crate::client::scripts::ScriptStartHandle;
use crate::client::settings::persistence::use_save_settings_silent;
use crate::client::settings::registry::{
    ScriptSettingsRegistryStoreExt, ScriptSettingsRegistryStoreImplExt,
};
use crate::client::settings::shortcut::registry::{
    ShortcutAction, ShortcutsRegistry, ShortcutsRegistryStoreImplExt,
};
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreExt};
use crate::client::templates::preview::{NewScriptView, RecordedScriptPreview};
use crate::monkey::model::parameters::{Parameter, ParameterSchema, ScriptFactory};
use crate::monkey::record::script::RecordedScriptCfg;

#[component]
pub fn ScriptSettingsView() -> Element {
    let mut save = (
        use_save_settings::<ScriptSettingsRegistry>(),
        use_save_settings_silent::<AllRecordedScripts>(),
    );
    let registry = use_settings::<ScriptSettingsRegistry>();
    rsx! {
        div { class: "flex flex-row min-h-0 bg-inherit justify-start gap-8",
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
        div { class: "flex flex-col w-96 min-h-0 bg-inherit gap-4",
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
        Tabs { default_value: "builtin", horizontal: true,
            TabList {
                TabTrigger {
                    class: "flex flex-row justify-center gap-2 items-center",
                    value: "builtin".to_string(),
                    index: 0usize,
                    Library { size: 20 }
                    "Builtin"
                }
                TabTrigger {
                    class: "flex flex-row justify-center gap-2 items-center",
                    value: "recorded".to_string(),
                    index: 1usize,
                    BookUser { size: 20 }
                    "Recorded"
                }
            }
            TabContent { index: 0usize, value: "builtin".to_string(), {iter_factories(&available)} }
            TabContent { index: 1usize, value: "recorded".to_string(),
                RecordedScriptsPreview { available: available.contains(&("recorded".to_owned())) }
            }
        }
    }
}

#[component]
fn RecordedScriptsPreview(available: bool) -> Element {
    let mut stored = use_settings::<AllRecordedScripts>();
    let mut focused = use_signal(|| None::<u64>);
    rsx! {
        div { class: "flex flex-col min-h-0 h-96 items-left gap-2 scrollbar-thumb-overlay0 scrollbar-gutter-stable overflow-auto",
            if let Some(id) = focused() && let Some(script) = stored.tokens().get(id) {
                RecordedScriptPreview { script, focused }
            } else {
                for script in stored.tokens().values() {
                    RecordedScriptSelectOption { script, available, focused }
                }
                NewScriptView {}
            }
        }
    }
}

#[component]
fn RecordedScriptSelectOption(
    script: Store<RecordedScriptCfg>,
    available: bool,
    focused: Signal<Option<u64>>,
) -> Element {
    let name = script.read().id();
    let label = script.read().name().to_owned();
    rsx! {
        FactorySelectOption {
            name,
            label,
            description: "{script.read().as_ref().len()} actions",
            available,
            onclick: move |_| focused.set(Some(name)),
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
    let mut factories: Vec<_> = inventory::iter::<ScriptFactory>
        .into_iter()
        .filter(|f| !f.has_key("recorded"))
        .collect();
    factories.sort_by_key(|f| (!available.contains(&f.key()), f.label()));
    factories.into_iter().map(move |factory| {
        rsx! {
            FactorySelectOption {
                name: factory.key(),
                label: factory.label(),
                description: factory.description(),
                available: available.contains(&factory.key()),
            }
        }
    })
}

#[component]
fn FactorySelectOption(
    name: String,
    label: String,
    description: Option<String>,
    available: bool,
    onclick: Option<Callback<()>>,
) -> Element {
    let mut registry = use_settings::<ScriptSettingsRegistry>();
    let cloned = name.clone();
    let variant = if !available {
        ItemVariant::Muted
    } else if onclick.is_none() {
        ItemVariant::Clickable
    } else {
        ItemVariant::Default
    };
    rsx! {
        Item {
            variant,
            size: ItemSize::Sm,
            onclick: move |_| {
                registry.choose(cloned.clone());
            },
            ItemMedia { variant: ItemMediaVariant::Icon,
                Book { size: 20, class: "text-overlay1" }
            }
            ItemContent {
                ItemTitle { {label} }
                if let Some(description) = description {
                    ItemDescription { {description} }
                }
            }
            ItemActions {
                if available {
                    if let Some(onclick) = onclick {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            onclick: move |_| onclick.call(()),
                            PencilLine { size: "20" }
                        }
                    }
                    SelectionMark { script: name.clone() }
                } else {
                    lucide::Lock { size: "20" }
                }
            }
        }
    }
}

#[component]
fn SelectionMark(script: String) -> Element {
    let mut registry = use_settings::<ScriptSettingsRegistry>();
    let cloned = script.clone();
    let checked = use_memo(move || enabled_state(registry, &cloned));
    rsx! {
        Checkbox {
            class: "w-12 h-12 rounded-full",
            checked,
            on_checked_change: move |enabled: CheckboxState| registry.set_enabled(&script, enabled.into()),
        }
    }
}

fn enabled_state(registry: Store<ScriptSettingsRegistry>, script: &str) -> Option<CheckboxState> {
    Some(if registry.is_enabled(script) {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    })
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
