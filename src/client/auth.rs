use std::collections::HashSet;

use dioxus::CapturedError;
use dioxus::prelude::*;

use super::components::Button;
use crate::client::components::Skeleton;
use crate::client::components::TabContent;
use crate::client::components::TabList;
use crate::client::components::TabTrigger;
use crate::client::components::Tabs;
use crate::client::scripts::ScriptStartHandle;
use crate::user::api::{sign_in, sign_up};

#[derive(Clone, Copy)]
pub struct AuthenticationState {
    authorized: Signal<bool>,
}

impl AuthenticationState {
    pub fn new() -> Self {
        Self {
            authorized: Signal::new(false),
        }
    }
}

/// Renders an action's `CapturedError` as a plain message for the user, without
/// the "error running server function: ... (details: ...)" wrapping.
fn readable_error(err: &CapturedError) -> String {
    match err.0.downcast_ref::<ServerFnError>() {
        Some(ServerFnError::ServerError { message, .. }) => message.clone(),
        _ => "Something went wrong, please try again".to_owned(),
    }
}

#[component]
pub fn AuthView() -> Element {
    let context = use_context::<AuthenticationState>();
    rsx! {
        if (context.authorized)() {
            SuspenseBoundary {
                fallback: move |_| rsx! {
                    Skeleton { class: "w-82 h-96" }
                },
                Profile {}
            }
        } else {
            Tabs {
                default_value: "signin",
                horizontal: true,
                max_width: "16rem",
                TabList {
                    TabTrigger { value: "signin".to_string(), index: 0usize, "Sign in" }
                    TabTrigger { value: "signup".to_string(), index: 1usize, "Sign up" }
                }
                TabContent { index: 0usize, value: "signin".to_string(), SignInForm {} }
                TabContent { index: 1usize, value: "signup".to_string(), SignUpForm {} }
            }
        }
    }
}

#[component]
fn Profile() -> Element {
    let mut scripts = use_context::<ScriptStartHandle>()
        .available_scripts()
        .suspend()?()?;
    scripts.sort();
    let scripts = scripts
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    rsx! {
        div { class: "flex flex-col gap-4",
            p { class: "text-lg", "Scripts available to you" }
            ul {
                {scripts.iter().map(|s| rsx! {
                    li { "{s}" }
                })}
            }
        }
    }
}

#[component]
fn SignInForm() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let context = use_context::<AuthenticationState>();
    let mut signin = use_action(move || try_sign_in(username, password, context));
    rsx! {
        div { class: "flex flex-col",
            input {
                class: "flex-1 m-1 p-2",
                oninput: move |e: FormEvent| username.set(e.value()),
                placeholder: "Name",
                value: username,
            }
            input {
                class: "flex-1 m-1 p-2",
                oninput: move |e: FormEvent| password.set(e.value()),
                placeholder: "Password",
                r#type: "password",
                value: password,
            }
            Button { onclick: move |_| signin.call(), disabled: signin.pending(),
                if signin.pending() {
                    "Checking..."
                } else {
                    "Sign in"
                }
            }
            if let Some(Err(err)) = signin.value() {
                p { "{readable_error(&err)}" }
            }
        }
    }
}

async fn try_sign_in(
    username: Signal<String>,
    password: Signal<String>,
    mut context: AuthenticationState,
) -> Result<()> {
    sign_in(username.to_string(), password.to_string()).await?;
    context.authorized.set(true);
    Ok(())
}

#[component]
fn SignUpForm() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let context = use_context::<AuthenticationState>();
    let mut signup = use_action(move || try_sign_up(username, password, context));
    rsx! {
        div { class: "flex flex-col",
            input {
                class: "flex-1 m-1 p-2",
                oninput: move |e: FormEvent| username.set(e.value()),
                placeholder: "Name",
                value: username,
            }
            input {
                class: "flex-1 m-1 p-2",
                oninput: move |e: FormEvent| password.set(e.value()),
                placeholder: "Password",
                r#type: "password",
                value: password,
            }
            Button { onclick: move |_| signup.call(), disabled: signup.pending(),
                if signup.pending() {
                    "Registering..."
                } else {
                    "Sign up"
                }
            }
            if let Some(Err(err)) = signup.value() {
                p { "{readable_error(&err)}" }
            }
        }
    }
}

async fn try_sign_up(
    username: Signal<String>,
    password: Signal<String>,
    mut context: AuthenticationState,
) -> Result<()> {
    sign_up(username.to_string(), password.to_string()).await?;
    try_sign_in(username, password, context).await
}
