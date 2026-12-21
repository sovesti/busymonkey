use std::time::Duration;

use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, X};

use crate::client::components::{Button, ButtonSize, ButtonVariant};
use crate::client::settings::persistence::{use_save_settings, use_settings};
use crate::client::templates::TokenIcon;
use crate::client::templates::persistence::{
    AllRecordedScripts, AllRecordedScriptsStoreExt, AllRecordedScriptsStoreImplExt,
};
use crate::monkey::model::{TimedToken, Token};
use crate::monkey::record::script::RecordedScript;

#[component]
pub fn RecordedScriptsPreview() -> Element {
    let mut stored = use_settings::<AllRecordedScripts>();
    let mut focused = use_signal(|| None::<u64>);
    rsx! {
        div { class: "flex flex-col",
            h3 { "Recorded scripts" }
            if let Some(id) = focused() && let Some(script) = stored.tokens().get(id) {
                RecordedScriptPreview { script, focused }
            } else {
                div { class: "grow p-2 m-4 min-h-0 w-4/5 scrollbar-thumb-overlay0 overflow-auto bg-mantle rounded-lg",
                    for script in stored.tokens().values() {
                        RecordedScriptItem { script, focused }
                    }
                }
            }
        }
    }
}

#[component]
fn RecordedScriptItem(script: Store<RecordedScript>, focused: Signal<Option<u64>>) -> Element {
    rsx! {
        button {
            class: "p-1",
            onclick: move |_| focused.set(Some(script.read().id())),
            "{script.read().name()}"
        }
    }
}

#[component]
fn RecordedScriptPreview(script: Store<RecordedScript>, focused: Signal<Option<u64>>) -> Element {
    let mut stored = use_settings::<AllRecordedScripts>();
    rsx! {
        div { class: "flex flex-row",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                onclick: move |_| focused.set(None),
                ArrowLeft {}
            }
            "{script.read().name()}"
        }
        div { class: "grow p-2 m-4 min-h-0 w-4/5 scrollbar-thumb-overlay0 overflow-auto bg-mantle rounded-lg",
            table { class: "min-h-0 w-full table-fixed",
                thead { class: "w-full",
                    tr { class: "w-full",
                        th { class: "w-1/8", "" }
                        th { class: "w-3/4 p-1 text-overlay0 text-md text-left", "Action" }
                        th { class: "w-1/8", "" }
                    }
                }
                tbody {
                    for (i, token) in script().into_iter().enumerate() {
                        tr { class: "border-t-1 border-crust",
                            TokenRow {
                                token,
                                ondelete: move |_| stored.remove(script.read().id(), i),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TokenRow(token: ReadSignal<Token>, ondelete: EventHandler<MouseEvent>) -> Element {
    rsx! {
        td { class: "p-1 text-overlay0",
            TokenIcon { token }
        }
        td { class: "p-1", "{TimedToken::new(Duration::ZERO, token())}" }
        td {
            Button {
                class: "hover:text-error mt-2 mb-2",
                variant: ButtonVariant::Transparent,
                size: ButtonSize::Icon,
                onclick: ondelete,
                X {}
            }
        }
    }
}
