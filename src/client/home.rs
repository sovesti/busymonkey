use std::time::Duration;

use crate::monkey::Instant;

use chrono::NaiveDateTime;
use dioxus::prelude::*;
use dioxus_icons::lucide::Clock3;

use crate::client::scripts::ScriptStartHandle;

#[component]
pub fn HomeView() -> Element {
    let script = use_context::<ScriptStartHandle>();
    let mut now = use_signal(Instant::now);

    use_future(move || async move {
        loop {
            #[cfg(not(feature = "web"))]
            tokio::time::sleep(Duration::from_secs(1)).await;

            #[cfg(feature = "web")]
            wasmtimer::tokio::sleep(Duration::from_secs(1)).await;

            now.set(Instant::now());
        }
    });

    let elapsed = match script.started()() {
        Some(start) => now().saturating_duration_since(start),
        None => script.elapsed()(),
    }
    .as_secs() as u32;
    let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(elapsed, 0)
        .unwrap_or_default()
        .format("%H:%M:%S")
        .to_string();

    rsx! {
        div { class: "m-5 rounded-2xl bg-mantle p-8 text-text shadow-md",

            div { class: "flex items-center justify-between gap-4",
                if script.running() {
                    div { class: "flex items-center gap-3 text-lg font-medium text-green-600",

                        span { class: "h-3 w-3 rounded-full bg-green-500" }

                        "Running"
                    }
                } else {
                    div { class: "flex items-center gap-3 text-lg font-medium text-overlay2",

                        span { class: "h-3 w-3 rounded-full bg-overlay2" }

                        "Stopped"
                    }
                }
            }

            h2 { class: "mt-8 text-xl font-semibold", "Script statistics" }

            div { class: "flex flex-row mt-4 gap-4",

                div { class: "flex-1 flex items-center gap-3 text-text",

                    Clock3 { size: 20 }
                    span { "Elapsed time" }
                }

                p { class: "text-2xl font-semibold tabular-nums", "{time}" }
            }
        }
    }
}
