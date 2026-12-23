mod activity;
mod auth;
mod components;
#[cfg(feature = "desktop")]
pub(crate) mod desktop;
mod home;
mod scripts;
mod settings;
mod templates;
mod views;

use dioxus::prelude::*;
use views::ViewsInSidebar;

use crate::monkey::record::use_input_channel_provider;
use settings::SettingsProvider;
use settings::registry::ScriptSettingsRegistry;

pub fn app() -> Element {
    use_input_channel_provider();
    rsx! {
        document::Link { rel: "icon", href: asset!("/assets/favicon.ico") }
        Stylesheet { href: asset!("/assets/dx-components-theme.css") }
        Stylesheet { href: asset!("/assets/main.css") }
        Stylesheet { href: asset!("/assets/tailwind.css") }
        main {
            div { class: "min-h-screen bg-base overflow-clip font-default",
                SettingsProvider { ViewsInSidebar {} }
            }
        }
    }
}
