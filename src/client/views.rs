use std::fmt::{self, Display};
use std::time::Duration;

#[cfg(not(feature = "web"))]
use std::time::Instant;
#[cfg(feature = "web")]
use wasmtimer::std::Instant;

use crate::client::components::{
    Button, ButtonAlignment, ButtonSize, ButtonVariant, SidebarContent, ToastProvider, use_sidebar,
};
use crate::client::templates::TemplatesView;
use dioxus::prelude::*;
use dioxus_icons::lucide::{BookDashed, CircleUser, Cog, House, ScrollText};

use super::auth::AuthView;
use super::components::{Sidebar, SidebarHeader, SidebarInset, SidebarProvider, SidebarTrigger};
use super::home::HomeView;
#[cfg(feature = "desktop")]
use super::scripts::use_shortcut_on_desktop;
use super::scripts::{ScriptsView, use_start_script};
use super::settings::SettingsView;

#[component]
pub fn ViewsInSidebar() -> Element {
    let current = use_signal(|| View::Scripts);

    let script = use_start_script();
    use_context_provider(|| script);

    let mut started_at = use_signal(|| None::<Instant>);
    use_context_provider(|| started_at);

    let mut elapsed_on_stop = use_signal(|| Duration::ZERO);
    use_context_provider(|| elapsed_on_stop);

    use_effect(move || {
        let running = script.pending();
        let start = *started_at.peek();

        match (running, start) {
            (true, None) => {
                elapsed_on_stop.set(Duration::ZERO);
                started_at.set(Some(Instant::now()));
            }
            (false, Some(start)) => {
                elapsed_on_stop.set(start.elapsed());
                started_at.set(None);
            }
            _ => {}
        }
    });

    #[cfg(feature = "desktop")]
    use_shortcut_on_desktop(script);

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
                    CurrentView { current }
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
enum View {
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
