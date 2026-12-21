pub(crate) mod persistence;
pub(crate) mod preview;
pub(crate) mod script;

use dioxus::prelude::*;
use dioxus_icons::lucide::{Keyboard, Mouse, MousePointer2, MousePointerClick, Play};

use crate::client::components::{Button, ButtonVariant};
use crate::client::settings::persistence::{
    use_save_settings, use_save_settings_silent, use_settings,
};
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreImplExt};
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreImplExt};
use crate::monkey::model::{TimedToken, Token};
use crate::monkey::record::running::{
    RunningScriptRecording, RunningScriptRecordingStoreExt, RunningScriptRecordingStoreImplExt,
};
use crate::monkey::record::storage::linear::LinearStoreExt;
use crate::monkey::record::storage::profiling::ProfileStoreExt;
use crate::monkey::record::storage::stoppable::StoppableStoreExt;
use crate::monkey::record::storage::truncate::TruncateMovesStoreExt;
use crate::monkey::record::use_recording;

type Recording = Store<RunningScriptRecording>;

fn use_recording_provider() -> RecordingContext {
    let stopped = use_signal(|| true);
    let name = use_signal(String::new);
    let recorded = use_settings::<AllRecordedScripts>();
    let profile = use_settings::<PersistentProfile>();
    let saves = (
        use_save_settings::<AllRecordedScripts>(),
        use_save_settings_silent::<PersistentProfile>(),
    );
    let ctx = RecordingContext {
        stopped,
        recorded,
        profile,
        saves,
        storage: None,
        name,
        future: None,
    };
    use_context_provider(move || ctx);
    ctx
}

#[derive(Clone, Copy)]
struct RecordingContext {
    recorded: Store<AllRecordedScripts>,
    profile: Store<PersistentProfile>,
    saves: (Action<(), ()>, Action<(), ()>),
    storage: Option<Recording>,
    stopped: Signal<bool>,
    name: Signal<String>,
    future: Option<UseFuture>,
}

impl RecordingContext {
    fn start(mut self) {
        self.stopped.set(false);
        let storage =
            use_store(move || RunningScriptRecording::new((self.name)(), self.stopped.into()));
        self.storage = Some(storage);
        self.future = Some(use_recording(storage));
    }

    fn stop(mut self) {
        self.stopped.set(true);
    }

    fn reset(mut self) {
        self.stop();
        self.storage = None;
        if let Some(mut future) = self.future {
            future.cancel();
            self.future = None;
        }
    }

    fn save(mut self) {
        if let Some(storage) = self.storage {
            self.recorded.create(storage.finish());
            self.profile.record(&storage.profile());
            self.saves.0.call();
            self.saves.1.call();
            self.storage = None;
        }
    }

    fn tokens(self) -> Option<Store<Vec<TimedToken>>> {
        Some(
            self.storage?
                .storage()
                .delegate()
                .delegate()
                .delegate()
                .all()
                .into(),
        )
    }
}

#[component]
pub fn TemplatesView() -> Element {
    let mut ctx = use_recording_provider();
    rsx! {
        if (ctx.stopped)() {
            ReadyToRecord {}
        } else {
            OngoingRecording {}
        }
    }
}

#[component]
fn ReadyToRecord() -> Element {
    let mut ctx: RecordingContext = use_context();
    rsx! {
        div { class: "flex flex-col min-h-0 items-center m-1",
            p { "Here you can record a new script." }
            p { "Choose a name for it, then click big button and start doing something business-like." }
            p { "When you are done, go back here and click \"Stop\"." }
            input {
                class: "",
                r#type: "text",
                placeholder: "E.g. \"Browse tasks\"",
                initial_value: "",
                required: true,
                value: ctx.name,
            }
            Button {
                variant: ButtonVariant::Round,
                disabled: ctx.name.read().is_empty(),
                onclick: move |_| ctx.start(),
                Play {}
            }
        }
    }
}

#[component]
fn OngoingRecording() -> Element {
    let mut ctx: RecordingContext = use_context();
    rsx! {
        div { class: "flex flex-col min-h-0 items-center m-1",
            div { class: "flex flex-row justify-end m-1 gap-4",
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| ctx.reset(),
                    "Reset"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: (ctx.stopped)(),
                    onclick: move |_| ctx.stop(),
                    "Stop"
                }
                Button {
                    variant: ButtonVariant::Solid,
                    disabled: !(ctx.stopped)(),
                    onclick: move |_| ctx.save(),
                    "Save"
                }
            }
            if let Some(store) = ctx.tokens() {
                TokensTable { store }
            }
        }
    }
}

#[component]
fn TokensTable(store: Store<Vec<TimedToken>>) -> Element {
    rsx! {
        div { class: "grow m-4 min-h-0 w-1/2 overflow-auto bg-mantle rounded-xl",
            table { class: "min-h-0 w-full table-fixed",
                thead { class: "w-full",
                    tr { class: "w-full",
                        th { class: "", "" }
                        th { class: "w-2/3 p-2 text-overlay0 text-md text-left", "Action" }
                        th { class: "p-1 text-overlay0 text-md text-left", "Time" }
                    }
                }
                tbody {
                    for token in store.iter() {
                        tr { class: "odd:bg-crust",
                            TokenRow { token }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TokenRow(token: ReadSignal<TimedToken>) -> Element {
    rsx! {
        td { class: "pl-4 text-overlay1",
            TokenIcon { token: token.map(TimedToken::token) }
        }
        td { class: "p-2", "{token}" }
        td { class: "text-left text-overlay1", {token.read().format_time()} }
    }
}

#[component]
pub fn TokenIcon(token: ReadSignal<Token>) -> Element {
    match token() {
        Token::Key(_, _) => rsx! {
            Keyboard { size: 24 }
        },
        Token::Button(_, _) => rsx! {
            MousePointerClick { size: 24 }
        },
        Token::MoveMouse(_, _, _) => rsx! {
            MousePointer2 { size: 24 }
        },
        Token::Scroll(_, _) => rsx! {
            Mouse { size: 24 }
        },
        _ => rsx! {},
    }
}
