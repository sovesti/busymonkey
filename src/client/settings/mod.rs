use dioxus::prelude::*;

use persistence::SettingsCategory;
use registry::ScriptSettingsRegistry;
use shortcut::ShortcutSettingsView;

use crate::client::components::{Skeleton, SkeletonCol, SkeletonRow};
use crate::client::settings::profile::PersistentProfile;
use crate::client::templates::persistence::AllRecordedScripts;

pub(crate) mod duration;
pub(crate) mod float;
pub(crate) mod persistence;
pub(crate) mod profile;
pub(crate) mod registry;
pub(crate) mod scripts;
pub(crate) mod shortcut;

#[component]
pub fn SettingsView() -> Element {
    rsx! {
        ShortcutSettingsView {}
    }
}

#[component]
pub fn SettingsProvider(children: Element) -> Element {
    rsx! {
        SuspenseBoundary {
            fallback: |_| rsx! {
                SkeletonView {}
            },
            SettingsProviderInner { children }
        }
    }
}

#[component]
fn SkeletonView() -> Element {
    rsx! {
        SkeletonRow {
            Skeleton { class: "w-12 h-112" }
            SkeletonCol {
                Skeleton { class: "w-128 h-12" }
                SkeletonRow {
                    Skeleton { class: "w-82 h-96" }
                    Skeleton { class: "w-42 h-96" }
                }
            }
        }
    }
}

#[component]
fn SettingsProviderInner(children: Element) -> Element {
    let settings = use_resource(ScriptSettingsRegistry::load_or_default).suspend()?();
    use_context_provider(|| settings);
    let settings = use_resource(AllRecordedScripts::load_or_default).suspend()?();
    use_context_provider(|| settings);
    let settings =
        use_resource(shortcut::registry::ShortcutsRegistry::load_or_default).suspend()?();
    use_context_provider(|| settings);
    let settings = use_resource(PersistentProfile::load_or_default).suspend()?();
    use_context_provider(|| settings);
    children
}
