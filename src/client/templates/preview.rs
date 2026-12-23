use std::time::Duration;

use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, Book, BookPlus, X};

use crate::client::components::{
    Button, ButtonSize, ButtonVariant, Item, ItemContent, ItemMedia, ItemMediaVariant, ItemSize,
    ItemTitle, ItemVariant,
};
use crate::client::settings::persistence::{use_save_settings, use_settings};
use crate::client::templates::TokenIcon;
use crate::client::templates::persistence::{
    AllRecordedScripts, AllRecordedScriptsStoreExt, AllRecordedScriptsStoreImplExt,
};
use crate::client::views::View;
use crate::monkey::model::{RecordedToken, TimedToken};
use crate::monkey::record::script::RecordedScript;

#[component]
pub fn NewScriptView() -> Element {
    let mut view = use_context::<Signal<View>>();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            class: "self-center",
            onclick: move |_| view.set(View::Templates),
            BookPlus { size: 20 }
            "New..."
        }
    }
}

#[component]
fn RecordedScriptItem(script: Store<RecordedScript>, focused: Signal<Option<u64>>) -> Element {
    rsx! {
        Item {
            variant: ItemVariant::Clickable,
            size: ItemSize::Sm,
            onclick: move |_| focused.set(Some(script.read().id())),
            ItemMedia { variant: ItemMediaVariant::Icon,
                Book { class: "text-overlay1" }
            }
            ItemContent {
                ItemTitle { "{script.read().name()}" }
            }
        }
    }
}

#[component]
pub fn RecordedScriptPreview(
    script: Store<RecordedScript>,
    focused: Signal<Option<u64>>,
) -> Element {
    let mut stored = use_settings::<AllRecordedScripts>();
    rsx! {
        div { class: "m-2 mb-10 min-h-0 w-full scrollbar-thumb-overlay0 overflow-auto bg-mantle rounded-lg",
            div { class: "flex flex-row min-h-0 gap-4 items-center",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    onclick: move |_| focused.set(None),
                    ArrowLeft {}
                }
                p { class: "text-subtext0 font-semibold", "{script.read().name()}" }
            }
            table { class: "min-h-0 w-full table-fixed",
                tbody {
                    for (i, token) in script().into_iter().enumerate() {
                        tr { class: "flex flex-row justify-between items-center not-first:border-t-1 not-first:border-crust",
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
fn TokenRow(token: ReadSignal<RecordedToken>, ondelete: EventHandler<MouseEvent>) -> Element {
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
