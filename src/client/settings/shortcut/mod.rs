pub(crate) mod registry;

use dioxus::prelude::*;

use super::persistence::{use_save_settings_silent, use_settings};
use registry::{ShortcutAction, ShortcutKeys, ShortcutsRegistry, ShortcutsRegistryStoreExt};

#[cfg(feature = "desktop")]
#[component]
pub(crate) fn GlobalShortcuts() -> Element {
    use crate::client::templates::RecordingContext;
    let recording = use_context::<RecordingContext>();
    let settings = use_settings::<ShortcutsRegistry>();
    let shortcuts = settings.read();
    rsx! {
        for action in ShortcutAction::ALL
            .into_iter()
            .filter(|action| {
                *action != ShortcutAction::StopRecording || recording.is_recording()
            })
        {
            GlobalShortcut {
                key: "{action:?}-{shortcuts.keys(action)}",
                action,
                keys: shortcuts.keys(action),
            }
        }
    }
}

#[cfg(feature = "desktop")]
#[component]
fn GlobalShortcut(action: ShortcutAction, keys: ShortcutKeys) -> Element {
    use crate::client::{scripts::ScriptStartHandle, templates::RecordingContext, views::View};
    use dioxus::desktop::HotKeyState;

    let script = use_context::<ScriptStartHandle>();
    let recording = use_context::<RecordingContext>();
    let mut view = use_context::<Signal<View>>();
    let shortcut = keys.to_string();
    let result = dioxus::desktop::use_global_shortcut(shortcut.as_str(), move |state| {
        if state == HotKeyState::Pressed {
            match action {
                ShortcutAction::ToggleScript => script.toggle(),
                ShortcutAction::StopRecording => {
                    if recording.is_recording() {
                        recording.stop();
                    }
                }
                ShortcutAction::ShowStatistics => view.set(View::Home),
            }
        }
    });
    if let Err(error) = result {
        return rsx! {
            p { "Cannot register {shortcut}: {error:?}" }
        };
    }
    rsx! {}
}

#[component]
pub(crate) fn ShortcutSettingsView() -> Element {
    let shortcuts = use_settings::<ShortcutsRegistry>();
    let mut save = use_save_settings_silent::<ShortcutsRegistry>();
    let mut editing = use_context::<Signal<Option<ShortcutAction>>>();
    use_drop(move || editing.set(None));
    let mut conflict = use_signal(|| None::<ShortcutAction>);

    rsx! {
        div { class: "w-full max-w-5xl text-text",

            h2 { class: "text-xl font-normal mb-6", "Настройки горячих клавиш" }

            table { class: "w-full table-fixed border-collapse",

                thead {
                    tr {
                        th {
                            class: "text-left font-normal text-lg pb-3",
                            style: "width: 37%;",
                            "Action"
                        }
                        th { class: "text-left font-normal text-lg pb-3", "Shortcut" }
                        th { style: "width: 116px;" }
                    }
                }

                tbody {
                    for action in ShortcutAction::ALL {
                        tr { class: "border-t border-surface1",

                            td { class: "py-3 pr-3", "{action.label()}" }

                            td { class: "py-3 pr-3",
                                if editing() == Some(action) {
                                    input {
                                        class: "w-full max-w-56 rounded-md border border-surface2 bg-base px-3 py-2 text-text focus:outline-2 focus:outline-blue-500",
                                        r#type: "text",
                                        readonly: true,
                                        placeholder: "Press shortcut...",
                                        onmounted: move |element| async move {
                                            let _ = element.data().set_focus(true).await;
                                        },
                                        onkeydown: move |event| {
                                            if let Some(keys) = shortcut_from_event(&event) {
                                                event.prevent_default();
                                                let other = shortcuts.read().conflict(action, keys);
                                                conflict.set(other);
                                                if other.is_none() {
                                                    shortcuts.known().insert(action, keys);
                                                    save.call();
                                                    editing.set(None);
                                                }
                                            }
                                        },
                                    }
                                    if let Some(other) = conflict() {
                                        p { "Already assigned to {other.label()}" }
                                    }
                                } else {
                                    "{shortcuts.read().keys(action)}"
                                }
                            }

                            td { class: "py-3 text-right",
                                if editing() == Some(action) {
                                    button {
                                        class: "rounded-full border border-surface2 px-4 py-1 hover:bg-surface0",
                                        onclick: move |_| editing.set(None),
                                        "Cancel"
                                    }
                                } else {
                                    button {
                                        class: "rounded-full border border-surface2 px-4 py-1 hover:bg-surface0",
                                        onclick: move |_| {
                                            conflict.set(None);
                                            editing.set(Some(action));
                                        },
                                        "Change"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(Err(error)) = save.value() {
                p { "Could not save shortcuts: {error}" }
            }
        }
    }
}

fn shortcut_from_event(event: &KeyboardEvent) -> Option<ShortcutKeys> {
    let code = event.code();
    let code_text = code.to_string();

    let symbol = code_text
        .strip_prefix("Key")
        .or(code_text.strip_prefix("Digit"));

    let mut recognized = false;

    if let Some(symbol) = symbol
        && symbol.len() == 1
    {
        recognized = true;
    } else if code_text == "Enter" || code_text == "Space" || code_text == "Escape" {
        recognized = true;
    } else if let Some(number) = code_text.strip_prefix("F")
        && let Ok(n) = number.parse::<u8>()
        && (1..=12).contains(&n)
    {
        recognized = true;
    }

    if !recognized {
        return None;
    }

    let modifiers = event.modifiers() & (Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT);

    Some(ShortcutKeys::new(code, modifiers))
}
