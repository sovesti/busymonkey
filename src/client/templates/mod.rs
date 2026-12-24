pub(crate) mod persistence;
pub(crate) mod preview;
pub(crate) mod script;

use dioxus::prelude::*;
use dioxus_icons::lucide::{Keyboard, Mouse, MousePointer2, MousePointerClick, Play};

use crate::client::components::{Button, ButtonSize, ButtonVariant};
use crate::client::settings::persistence::{
    use_save_settings, use_save_settings_silent, use_settings,
};
use crate::client::settings::profile::{PersistentProfile, PersistentProfileStoreImplExt};
use crate::client::settings::shortcut::registry::{ShortcutAction, ShortcutsRegistry};
use crate::client::templates::persistence::{AllRecordedScripts, AllRecordedScriptsStoreImplExt};
use crate::monkey::model::{RecordedToken, TimedToken, Token};
use crate::monkey::record::running::RunningScriptRecording;
use crate::monkey::record::storage::RecordingStorage;
use crate::monkey::record::storage::linear::LinearStoreExt;
use crate::monkey::record::storage::profiling::ProfileStoreExt;
use crate::monkey::record::storage::stoppable::StoppableStoreExt;
use crate::monkey::record::storage::truncate::TruncateMovesStoreExt;
use crate::monkey::record::use_recording;

#[component]
pub fn RecordingContextProvider(children: Element) -> Element {
    let stopped = use_signal(|| true);
    let name = use_signal(String::new);
    let ctx = RecordingContext {
        stopped,
        started: use_signal(|| false),
        recorded: use_settings(),
        profile: use_settings(),
        saves: (
            use_save_settings::<AllRecordedScripts>(),
            use_save_settings_silent::<PersistentProfile>(),
        ),
        storage: RunningScriptRecording::new(name, stopped.into()),
        name,
        action: use_recording(),
    };
    use_context_provider(move || ctx);
    rsx! {
        {children}
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RecordingContext {
    recorded: Store<AllRecordedScripts>,
    profile: Store<PersistentProfile>,
    saves: (Action<(), ()>, Action<(), ()>),
    storage: RunningScriptRecording,
    stopped: Signal<bool>,
    started: Signal<bool>,
    name: Signal<String>,
    action: Action<(RunningScriptRecording,), ()>,
}

impl RecordingContext {
    fn start(mut self) {
        self.stopped.set(false);
        self.started.set(true);
        self.action.call(self.storage);
    }

    pub(crate) fn is_recording(self) -> bool {
        (self.started)() && !(self.stopped)()
    }

    pub(crate) fn stop(mut self) {
        self.stopped.set(true);
    }

    fn reset(mut self) {
        self.stop();
        self.started.set(false);
        self.storage.reset();
        self.action.cancel();
        self.name.set("".to_owned());
    }

    fn save(mut self) {
        self.recorded.create(self.storage.finish());
        self.profile.record(&self.storage.profile());
        self.saves.0.call();
        self.saves.1.call();
        self.reset();
    }
}

#[component]
pub fn TemplatesView() -> Element {
    let mut ctx: RecordingContext = use_context();
    rsx! {
        if (ctx.started)() {
            OngoingRecording {}
        } else {
            ReadyToRecord {}
        }
    }
}

#[component]
fn ReadyToRecord() -> Element {
    let keys = use_settings::<ShortcutsRegistry>()
        .read()
        .keys(ShortcutAction::StopRecording);
    let mut ctx: RecordingContext = use_context();
    rsx! {
        div { class: "flex flex-col rounded-xl self-center w-172 h-112 min-h-0 items-center p-4 m-1 gap-6 bg-mantle shadow-md",
            p { "Here you can record a new script." }
            p {
                span { "Choose a name for it, then click big button and start doing something " }
                span { class: "italic", "business-like" }
                span { "." }
            }
            p {
                span { "When you are done, press {keys} or click " }
                span { class: "outline-1 outline-overlay1 rounded-lg p-1 pl-3 pr-3 m-2 font-medium shadow-md",
                    "Stop"
                }
                span { "." }
            }
            input {
                class: "p-2 outline-1 outline-overlay1 rounded-md focus:outline-2",
                r#type: "text",
                placeholder: "E.g. Browse tasks",
                initial_value: "",
                value: (ctx.name)(),
                required: true,
                oninput: move |evt| ctx.name.set(evt.value()),
            }
            Button {
                variant: ButtonVariant::Solid,
                size: ButtonSize::Big,
                class: "flex shrink-0 grow-0",
                disabled: ctx.name.read().is_empty(),
                onclick: move |_| ctx.start(),
                Play { size: 36 }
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
            TokensTable { store: ctx.storage.tokens() }
        }
    }
}

#[component]
fn TokensTable(store: Store<Vec<TimedToken>>) -> Element {
    rsx! {
        div { class: "grow m-4 min-h-0 w-3/5 overflow-auto bg-mantle rounded-xl scrollbar-thumb-overlay0",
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
pub fn TokenIcon(token: ReadSignal<RecordedToken>) -> Element {
    use RecordedToken::{BrowserClick, Enigo};
    match token() {
        Enigo(Token::Key(_, _)) => rsx! {
            Keyboard { size: 24 }
        },
        Enigo(Token::Button(_, _)) | BrowserClick { .. } => rsx! {
            MousePointerClick { size: 24 }
        },
        Enigo(Token::MoveMouse(_, _, _)) => rsx! {
            MousePointer2 { size: 24 }
        },
        Enigo(Token::Scroll(_, _)) => rsx! {
            Mouse { size: 24 }
        },
        _ => rsx! {},
    }
}
