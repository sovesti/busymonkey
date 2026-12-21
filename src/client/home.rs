use std::time::Duration;

use crate::monkey::Instant;

use dioxus::prelude::*;
use dioxus_icons::lucide::{Clock3, Keyboard, Mouse, MousePointer2, MousePointerClick};

use crate::client::scripts::ScriptStartHandle;

#[component]
pub fn HomeView() -> Element {
    let script = use_context::<ScriptStartHandle>();
    let mut now = use_signal(Instant::now);
    let mut visible = use_signal(|| [true; 4]);
    let mut hovered = use_signal(|| None::<(usize, usize)>);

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
    .as_secs();
    let time = format!(
        "{:02}:{:02}:{:02}",
        elapsed / 3600,
        elapsed / 60 % 60,
        elapsed % 60
    );
    let activity = script.activity();
    let activity = activity.read();
    let totals = activity.totals;
    let timeline = activity.timeline(elapsed);
    let interval_seconds = timeline.interval_seconds;
    let started_at = script.started_at()();
    let clock_time = |seconds| format_system_time(started_at.as_ref(), seconds);
    let samples = timeline.samples;
    let units = ["presses", "clicks", "px", "px"];
    let shown = visible();
    let peak = samples
        .iter()
        .flat_map(|(_, counts)| {
            counts
                .iter()
                .enumerate()
                .filter_map(|(index, count)| shown[index].then_some(*count))
        })
        .max()
        .unwrap_or(0);
    let x = |i: usize| (i + 1) as f64 * 500.0 / samples.len() as f64;
    let step = peak.div_ceil(4).max(1);
    let ceiling = step * 4;
    let series = [
        ("Keyboard", "#3b82f6"),
        ("Clicks", "#4caf50"),
        ("Movement", "#ef4444"),
        ("Scroll", "#eab308"),
    ];

    rsx! {
        Stylesheet { href: asset!("/assets/activity.css") }
        section { class: "activity-home bg-mantle text-text",
            div { class: if script.running() { "activity-status is-running" } else { "activity-status" },
                span { class: "activity-status-dot" }
                if script.running() {
                    "Running"
                } else {
                    "Stopped"
                }
            }
            h2 { "Script statistics" }
            div { class: "activity-elapsed",
                span { class: "activity-label",
                    Clock3 { size: 16 }
                    "Elapsed time"
                }
                span { class: "activity-number", "{time}" }
            }
            div { class: "activity-metrics",
                div {
                    span { class: "activity-label",
                        Keyboard { size: 16 }
                        "Keystrokes"
                    }
                    p { class: "activity-total", "{totals[0]}" }
                }
                div {
                    span { class: "activity-label",
                        MousePointerClick { size: 16 }
                        "Mouse clicks"
                    }
                    p { class: "activity-total", "{totals[1]}" }
                }
                div {
                    span { class: "activity-label",
                        MousePointer2 { size: 16 }
                        "Mouse distance"
                    }
                    p { class: "activity-total", "{totals[2]} px" }
                }
                div {
                    span { class: "activity-label",
                        Mouse { size: 16 }
                        "Scroll distance"
                    }
                    p { class: "activity-total", "{totals[3]} px" }
                }
            }
            if !script.running() && (elapsed > 0 || totals != [0; 4]) {
                div { class: "activity-chart-heading",
                    h3 { "Activity timeline" }
                }
                div {
                    class: "activity-chart",
                    role: "group",
                    aria_label: "Activity for the entire last run, in non-overlapping intervals",
                    div { class: "activity-y-axis",
                        for tick in (0..=4).rev() {
                            span { "{tick * step}" }
                        }
                    }
                    div {
                        class: "activity-plot-area",
                        onmouseleave: move |_| hovered.set(None),
                        svg {
                            class: "activity-plot",
                            view_box: "-5 -5 510 210",
                            preserve_aspect_ratio: "none",
                            for tick in 0..=4 {
                                line {
                                    x1: "0",
                                    x2: "500",
                                    y1: "{tick * 50}",
                                    y2: "{tick * 50}",
                                    class: "activity-grid-line",
                                }
                            }
                            for (index, (name, color)) in series.iter().enumerate() {
                                if visible()[index] {
                                    polyline {
                                        points: samples
                                            .iter()
                                            .enumerate()
                                            .map(|(i, (_, counts))| {
                                                format!("{},{}", x(i), 200.0 - counts[index] as f64 / ceiling as f64 * 200.0)
                                            })
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                        fill: "none",
                                        stroke: "{color}",
                                        stroke_width: "2",
                                        vector_effect: "non-scaling-stroke",
                                    }
                                    for (i, (_, counts)) in samples.iter().enumerate() {
                                        circle {
                                            cx: "{x(i)}",
                                            cy: "{200.0 - counts[index] as f64 / ceiling as f64 * 200.0}",
                                            r: if hovered() == Some((i, index)) { "5" } else { "3" },
                                            fill: "{color}",
                                            class: "activity-point",
                                            tabindex: "0",
                                            "aria-label": "{name}: {counts[index]} {units[index]}",
                                            onmouseenter: move |_| hovered.set(Some((i, index))),
                                            onmouseleave: move |_| hovered.set(None),
                                            onfocus: move |_| hovered.set(Some((i, index))),
                                            onblur: move |_| hovered.set(None),
                                            onclick: move |_| hovered.set(Some((i, index))),
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((i, index)) = hovered()
                            .filter(|(i, index)| *i < samples.len() && shown[*index])
                        {
                            div {
                                class: "activity-tooltip",
                                role: "status",
                                style: point_tooltip_style(x(i), samples[i].1[index], ceiling),
                                strong {
                                    "{clock_time(i as f64 * interval_seconds)}–{clock_time(samples[i].0)}"
                                }
                                div { class: "activity-tooltip-row",
                                    span {
                                        i { style: "background: {series[index].1}" }
                                        "{series[index].0}"
                                    }
                                    b { "{samples[i].1[index]} {units[index]}" }
                                }
                            }
                        }
                        div { class: "activity-x-axis",
                            for i in 0..=samples.len() {
                                span { style: label_style(i, samples.len() + 1),
                                    "{clock_time(i as f64 * interval_seconds)}"
                                }
                            }
                        }

                    }
                }
                p { class: "activity-chart-help", "Hover over a point for details." }
                div { class: "activity-legend",
                    for (index, (name, color)) in series.iter().enumerate() {
                        button {
                            r#type: "button",
                            aria_pressed: visible()[index],
                            title: if visible()[index] { format!("Hide {name}") } else { format!("Show {name}") },
                            onclick: move |_| {
                                let shown = visible()[index];
                                visible.write()[index] = !shown;
                                hovered.set(None);
                            },
                            i { style: "background: {color}" }
                            "{name}"
                        }
                    }
                }
                p { class: "activity-chart-help",
                    "Click a name to show or hide its line. The scale adjusts to visible lines."
                }
            }
        }
    }
}

fn format_system_time(
    started_at: Option<&chrono::DateTime<chrono::Local>>,
    seconds: f64,
) -> String {
    started_at.map_or_else(
        || "—".into(),
        |start| {
            (*start + chrono::Duration::milliseconds((seconds * 1000.0).round() as i64))
                .format("%H:%M:%S")
                .to_string()
        },
    )
}

fn point_tooltip_style(x: f64, value: u64, ceiling: u64) -> String {
    let left = (x + 5.0) / 510.0 * 100.0;
    let y = (205.0 - value as f64 / ceiling as f64 * 200.0) / 210.0 * 240.0;
    let top = if y > 95.0 { y - 82.0 } else { y + 14.0 };
    format!(
        "left: clamp(8px, calc({left}% - 90px), calc(100% - 188px)); right: auto; top: {top}px;"
    )
}

fn label_style(index: usize, len: usize) -> String {
    let left = if len == 1 {
        100.0
    } else {
        index as f64 * 100.0 / (len - 1) as f64
    };
    let offset = if index == len - 1 {
        -100
    } else if index == 0 {
        0
    } else {
        -50
    };
    format!("left: {left}%; transform: translateX({offset}%);")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn displays_local_clock_time_across_midnight() {
        let start = chrono::Local
            .with_ymd_and_hms(2026, 12, 21, 23, 59, 50)
            .unwrap();
        assert_eq!(format_system_time(Some(&start), 0.0), "23:59:50");
        assert_eq!(format_system_time(Some(&start), 20.0), "00:00:10");
        assert_eq!(format_system_time(None, 20.0), "—");
    }
}
