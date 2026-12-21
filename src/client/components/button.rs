use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

#[css_module("/src/client/components/button.css")]
struct Styles;

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonVariant {
    #[default]
    Primary,
    Solid,
    Ghost,
    Transparent,
    Round,
}

impl ButtonVariant {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => {
                "bg-surface0 text-text enabled:hover:bg-surface1 enabled:hover:shadow-md"
            }
            ButtonVariant::Solid => {
                "bg-peach2 text-base enabled:hover:bg-peach1 enabled:hover:text-mantle disabled:bg-crust disabled:text-overlay0 enabled:hover:shadow-md"
            }
            ButtonVariant::Ghost => {
                "bg-mantle text-text enabled:hover:bg-crust disabled:bg-crust enabled:hover:shadow-md"
            }
            ButtonVariant::Transparent => "bg-mantle text-text",
            ButtonVariant::Round => {
                "bg-surface0 text-text enabled:hover:bg-surface1 enabled:hover:shadow-md rounded-full"
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonSize {
    #[default]
    Default,
    Icon,
}

impl ButtonSize {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonSize::Default => "default",
            ButtonSize::Icon => "icon",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonAlignment {
    #[default]
    Center,
    Left,
}

impl ButtonAlignment {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonAlignment::Center => "justify-center",
            ButtonAlignment::Left => "justify-start",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] alignment: ButtonAlignment,
    #[props(extends=GlobalAttributes)]
    #[props(extends=button)]
    attributes: Vec<Attribute>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        class: Styles::dx_button,
        class: "items-center",
        class: alignment.class(),
        class: variant.class(),
        "data-size": size.class(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        button {
            onclick: move |event| {
                if let Some(f) = &onclick {
                    f.call(event);
                }
            },
            onmousedown: move |event| {
                if let Some(f) = &onmousedown {
                    f.call(event);
                }
            },
            onmouseup: move |event| {
                if let Some(f) = &onmouseup {
                    f.call(event);
                }
            },
            onkeydown: move |event| {
                if let Some(f) = &onkeydown {
                    f.call(event);
                }
            },
            ..merged,
            {children}
        }
    }
}
