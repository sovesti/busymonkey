use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[component]
pub fn SkeletonRow(children: Element) -> Element {
    rsx! {
        div { class: "flex flex-row min-h-0 gap-4", {children} }
    }
}

#[component]
pub fn SkeletonCol(children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col min-h-0 gap-4", {children} }
    }
}

#[component]
pub fn Skeleton(class: String) -> Element {
    rsx! {
        div { class: "rounded-xl bg-crust animate-pulse {class}" }
    }
}
