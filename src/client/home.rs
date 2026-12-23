use std::time::Duration;

use crate::monkey::Instant;

use dioxus::prelude::*;
use dioxus_icons::lucide::{Clock3, Keyboard, Mouse, MousePointer2, MousePointerClick};

use crate::client::activity::{ActivityMetric, Counts, Metrics};
use crate::client::scripts::ScriptStartHandle;

impl ActivityMetric {
    fn name(self) -> &'static str {
        match self {
            Self::Keyboard => "Keyboard",
            Self::Clicks => "Clicks",
            Self::Movement => "Movement",
            Self::Scroll => "Scroll",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Keyboard => "Keystrokes",
            Self::Clicks => "Mouse clicks",
            Self::Movement => "Mouse distance",
            Self::Scroll => "Scroll distance",
        }
    }

    fn icon(self) -> Element {
        match self {
            Self::Keyboard => rsx! {
                Keyboard { size: 16 }
            },
            Self::Clicks => rsx! {
                MousePointerClick { size: 16 }
            },
            Self::Movement => rsx! {
                MousePointer2 { size: 16 }
            },
            Self::Scroll => rsx! {
                Mouse { size: 16 }
            },
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Keyboard => "presses",
            Self::Clicks => "clicks",
            Self::Movement | Self::Scroll => "px",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Keyboard => "var(--color-chart-blue)",
            Self::Clicks => "var(--color-chart-green)",
            Self::Movement => "var(--color-chart-red)",
            Self::Scroll => "var(--color-chart-yellow)",
        }
    }
}

fn chart_y(value: u64, peak: u64) -> f64 {
    200.0 * (1.0 - value as f64 / peak.max(1) as f64)
}

#[component]
pub fn HomeView() -> Element {
    let script = use_context::<ScriptStartHandle>();
    let mut now = use_signal(Instant::now);
    let mut hidden = use_signal(Metrics::<bool>::default);
    let mut hovered = use_signal(|| None::<(usize, ActivityMetric)>);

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
    let peaks = timeline.peaks();
    let samples = timeline.samples;
    let x = |i: usize| (i + 1) as f64 * 500.0 / samples.len() as f64;
    let y = |i: usize, metric: ActivityMetric| chart_y(samples[i].1[metric], peaks[metric]);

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
                for metric in ActivityMetric::ALL {
                    div {
                        span { class: "activity-label",
                            {metric.icon()}
                            "{metric.label()}"
                        }
                        p { class: "activity-total",
                            "{totals[metric]}"
                            if metric.unit() == "px" {
                                " px"
                            }
                        }
                    }
                }
            }
            if !script.running() && (elapsed > 0 || totals != Counts::default()) {
                div { class: "activity-chart-heading",
                    h3 { "Activity timeline" }
                }
                div {
                    class: "activity-chart",
                    role: "group",
                    aria_label: "Activity for the entire last run, in non-overlapping intervals",
                    div { class: "activity-y-axis",
                        for tick in (0..=4).rev() {
                            span { "{tick * 25}%" }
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
                            for metric in ActivityMetric::ALL {
                                if !hidden()[metric] {
                                    polyline {
                                        points: samples
                                            .iter()
                                            .enumerate()
                                            .map(|(i, _)| { format!("{},{}", x(i), y(i, metric)) })
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                        fill: "none",
                                        stroke: "{metric.color()}",
                                        stroke_width: "2",
                                        vector_effect: "non-scaling-stroke",
                                    }
                                    for (i, (_, counts)) in samples.iter().enumerate() {
                                        circle {
                                            cx: "{x(i)}",
                                            cy: "{y(i, metric)}",
                                            r: if hovered() == Some((i, metric)) { "5" } else { "3" },
                                            fill: "{metric.color()}",
                                            class: "activity-point",
                                            tabindex: "0",
                                            "aria-label": "{metric.name()}: {counts[metric]} {metric.unit()}",
                                            onmouseenter: move |_| hovered.set(Some((i, metric))),
                                            onmouseleave: move |_| hovered.set(None),
                                            onfocus: move |_| hovered.set(Some((i, metric))),
                                            onblur: move |_| hovered.set(None),
                                            onclick: move |_| hovered.set(Some((i, metric))),
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((i, metric)) = hovered()
                            .filter(|(i, metric)| *i < samples.len() && !hidden()[*metric])
                        {
                            div {
                                class: "activity-tooltip",
                                role: "status",
                                style: point_tooltip_style(x(i), y(i, metric)),
                                strong {
                                    "{clock_time(i as f64 * interval_seconds)}–{clock_time(samples[i].0)}"
                                }
                                div { class: "activity-tooltip-row",
                                    span {
                                        i { style: "background: {metric.color()}" }
                                        "{metric.name()}"
                                    }
                                    b { "{samples[i].1[metric]} {metric.unit()}" }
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
                p { class: "activity-chart-help",
                    "100% is each line’s peak. Hover over a point for details."
                }
                div { class: "activity-legend",
                    for metric in ActivityMetric::ALL {
                        button {
                            r#type: "button",
                            aria_pressed: !hidden()[metric],
                            title: if !hidden()[metric] { format!("Hide {}", metric.name()) } else { format!("Show {}", metric.name()) },
                            onclick: move |_| {
                                let shown = !hidden()[metric];
                                hidden.write()[metric] = shown;
                                hovered.set(None);
                            },
                            i { style: "background: {metric.color()}" }
                            "{metric.name()}"
                        }
                    }
                }
                p { class: "activity-chart-help", "Click a name to show or hide its line." }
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

fn point_tooltip_style(x: f64, chart_y: f64) -> String {
    let left = (x + 5.0) / 510.0 * 100.0;
    let y = (5.0 + chart_y) / 210.0 * 240.0;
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
    fn scales_each_metric_to_its_own_peak_and_handles_idle_lines() {
        use crate::client::activity::Activity;
        use crate::monkey::model::{Button, Coordinate, Direction, Token};
        use ActivityMetric::{Clicks, Keyboard, Movement};

        let mut activity = Activity::default();
        for second in [1, 11, 12] {
            activity.record(second, &Token::Button(Button::Left, Direction::Click));
        }
        activity.record(1, &Token::MoveMouse(2000, 0, Coordinate::Rel));
        activity.record(11, &Token::MoveMouse(1000, 0, Coordinate::Rel));
        let timeline = activity.timeline(60);
        let peaks = timeline.peaks();
        let first = timeline.samples[0].1;
        assert_eq!(chart_y(first[Clicks], peaks[Clicks]), 100.0);
        assert_eq!(chart_y(first[Movement], peaks[Movement]), 0.0);
        assert_eq!(chart_y(first[Keyboard], peaks[Keyboard]), 200.0);
        assert_eq!(
            chart_y(timeline.samples[1].1[Movement], peaks[Movement]),
            100.0
        );
    }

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
