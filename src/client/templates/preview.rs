use std::time::Duration;

use dioxus::prelude::*;
use dioxus_icons::lucide::X;

use crate::client::components::{Button, ButtonSize, ButtonVariant};
use crate::client::settings::persistence::{use_save_settings, use_settings};
use crate::client::templates::TokenIcon;
use crate::client::templates::persistence::{
    PersistentRecordedScript, PersistentRecordedScriptStoreExt,
    PersistentRecordedScriptStoreImplExt,
};
use crate::monkey::model::{TimedToken, Token};
use crate::monkey::record::script::RecordedScript;

#[component]
pub fn RecordedScriptPreview() -> Element {
    let mut stored = use_settings::<PersistentRecordedScript>();
    rsx! {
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
                    for (i, token) in stored.tokens().read().as_ref().clone().into_iter().enumerate() {
                        tr { class: "border-t-1 border-crust",
                            TokenRow {
                                token,
                                ondelete: move |_| stored.remove(i),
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
