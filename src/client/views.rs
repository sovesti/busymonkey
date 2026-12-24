use std::fmt::{self, Display};

use crate::client::auth::AuthenticationState;
use crate::client::components::{
    Button, ButtonAlignment, ButtonSize, ButtonVariant, SidebarContent, ToastProvider, use_sidebar,
};
use crate::client::scripts::StartScriptProvider;
#[cfg(feature = "desktop")]
use crate::client::settings::shortcut::GlobalShortcuts;
use crate::client::templates::{RecordingContextProvider, TemplatesView};
use dioxus::prelude::*;
use dioxus_icons::lucide::{BookDashed, CircleUser, Cog, House, ScrollText};

use super::auth::AuthView;
use super::components::{Sidebar, SidebarHeader, SidebarInset, SidebarProvider, SidebarTrigger};
use super::home::HomeView;
use super::scripts::ScriptsView;
use super::settings::SettingsView;

#[component]
pub fn ViewsInSidebar() -> Element {
    let current = use_signal(|| View::Scripts);
    use_context_provider(|| current);
    use_context_provider(AuthenticationState::new);
    let editing =
        use_signal(|| None::<crate::client::settings::shortcut::registry::ShortcutAction>);
    use_context_provider(|| editing);
    #[cfg(feature = "desktop")]
    let bindings = rsx! {
        if editing().is_none() {
            GlobalShortcuts {}
        }
    };
    #[cfg(not(feature = "desktop"))]
    let bindings = rsx! {};

    rsx! {
        SidebarProvider { default_open: false,
            Sidebar {
                SidebarHeader {
                    SidebarTrigger { class: "self-end" }
                }
                SidebarContent {
                    for view in views() {
                        ViewButton { view, current }
                    }
                }
            }
            SidebarInset {
                ToastProvider {
                    StartScriptProvider {
                        RecordingContextProvider {
                            {bindings}
                            CurrentView { current }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ViewButton(view: View, mut current: Signal<View>) -> Element {
    let ctx = use_sidebar();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            alignment: ButtonAlignment::Left,
            size: if ctx.open() { ButtonSize::Default } else { ButtonSize::Icon },
            onclick: move |_| current.set(view),
            disabled: view == current(),
            Icon { view }
            if ctx.open() {
                span { "{view}" }
            }
        }
    }
}

#[component]
fn CurrentView(current: Signal<View>) -> Element {
    match current() {
        View::Home => rsx! {
            HomeView {}
        },
        View::Account => rsx! {
            AuthView {}
        },
        View::Scripts => rsx! {
            ScriptsView {}
        },
        View::Settings => rsx! {
            SettingsView {}
        },
        View::Templates => rsx! {
            TemplatesView {}
        },
    }
}

fn views() -> Vec<View> {
    vec![
        View::Home,
        View::Account,
        View::Scripts,
        View::Settings,
        View::Templates,
    ]
}

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Home,
    Account,
    Scripts,
    Settings,
    Templates,
}

impl Display for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                View::Home => "Home",
                View::Account => "Account",
                View::Scripts => "Scripts",
                View::Settings => "Settings",
                View::Templates => "Templates",
            }
        )
    }
}

#[component]
fn Icon(view: View) -> Element {
    match view {
        View::Home => rsx! {
            House {}
        },
        View::Account => rsx! {
            CircleUser {}
        },
        View::Scripts => rsx! {
            ScrollText {}
        },
        View::Settings => rsx! {
            Cog {}
        },
        View::Templates => rsx! {
            BookDashed {}
        },
    }
}
