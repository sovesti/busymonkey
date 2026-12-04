use std::time::{Duration, Instant};

use dioxus::prelude::*;
use dioxus_icons::lucide::Clock3;

#[component]
pub fn HomeView() -> Element {
    let script = use_context::<Action<(), ()>>();
    let started_at = use_context::<Signal<Option<Instant>>>();
    let elapsed_on_stop = use_context::<Signal<Duration>>();
    let mut now = use_signal(Instant::now);

    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            now.set(Instant::now());
        }
    });

    let elapsed = match started_at() {
        Some(start) => now().saturating_duration_since(start).as_secs(),
        None => elapsed_on_stop().as_secs(),
    };

    let hours = elapsed / 3600;
    let minutes = (elapsed / 60) % 60;
    let seconds = elapsed % 60;

    let time = format!("{hours:02}:{minutes:02}:{seconds:02}");

    rsx! {
        div {
            class: "m-5 rounded-2xl bg-[#e5e8f0] p-8 text-[#444b5a] shadow-sm",

            div {
                class: "flex items-center justify-between gap-4",

                h1 {
                    class: "text-2xl font-semibold",
                    "Home"
                }

                if script.pending() {
                    div {
                        class: "flex items-center gap-3 text-lg font-medium text-green-600",

                        span {
                            class: "h-3 w-3 rounded-full bg-green-500"
                        }

                        "Running"
                    }
                } else {
                    div {
                        class: "flex items-center gap-3 text-lg font-medium text-[#687386]",

                        span {
                            class: "h-3 w-3 rounded-full bg-[#939aaa]"
                        }

                        "Stopped"
                    }
                }
            }

            h2 {
                class: "mt-8 text-lg font-semibold",
                "Script statistics"
            }

            div {
                class: "mt-10",

                div {
                    class: "flex items-center gap-3 text-[#687386]",

                    Clock3 { size: 20 }
                    span { "Elapsed time" }
                }

                p {
                    class: "mt-4 text-3xl font-semibold tabular-nums",
                    "{time}"
                }
            }
        }
    }
}
