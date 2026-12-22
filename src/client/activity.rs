use std::collections::BTreeMap;

use crate::monkey::model::{Coordinate, Direction, Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityMetric {
    Keyboard,
    Clicks,
    Movement,
    Scroll,
}

impl ActivityMetric {
    pub const ALL: [Self; 4] = [Self::Keyboard, Self::Clicks, Self::Movement, Self::Scroll];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Metrics<T>([T; ActivityMetric::ALL.len()]);

impl<T> std::ops::Index<ActivityMetric> for Metrics<T> {
    type Output = T;

    fn index(&self, metric: ActivityMetric) -> &T {
        &self.0[metric as usize]
    }
}

impl<T> std::ops::IndexMut<ActivityMetric> for Metrics<T> {
    fn index_mut(&mut self, metric: ActivityMetric) -> &mut T {
        &mut self.0[metric as usize]
    }
}

pub type Counts = Metrics<u64>;

const MAX_INTERVALS: u64 = 6;
const SCROLL_PIXELS_PER_UNIT: u64 = 30;

#[derive(Clone, Debug, Default)]
pub struct Activity {
    pub totals: Counts,
    seconds: BTreeMap<u64, Counts>,
    cursor: Option<(f64, f64)>,
    distance: f64,
    last_event_second: u64,
}

pub struct Timeline {
    pub interval_seconds: f64,
    pub samples: Vec<(f64, Counts)>,
}

impl Timeline {
    pub fn peaks(&self) -> Counts {
        let mut peaks = Counts::default();
        for (_, counts) in &self.samples {
            for metric in ActivityMetric::ALL {
                peaks[metric] = peaks[metric].max(counts[metric]);
            }
        }
        peaks
    }
}

impl Activity {
    pub fn with_cursor((x, y): (i32, i32)) -> Self {
        Self {
            cursor: Some((f64::from(x), f64::from(y))),
            ..Self::default()
        }
    }

    pub fn record(&mut self, second: u64, token: &Token) {
        let (metric, amount) = match token {
            Token::Key(_, Direction::Press | Direction::Click)
            | Token::Raw(_, Direction::Press | Direction::Click) => (ActivityMetric::Keyboard, 1),
            Token::Text(text) => (ActivityMetric::Keyboard, text.chars().count() as u64),
            Token::Button(_, Direction::Press | Direction::Click) => (ActivityMetric::Clicks, 1),
            Token::MoveMouse(x, y, coordinate) => {
                let (x, y) = (f64::from(*x), f64::from(*y));
                let distance = match coordinate {
                    Coordinate::Abs => {
                        let previous = self.cursor.replace((x, y));
                        previous.map_or(0.0, |(px, py)| (x - px).hypot(y - py))
                    }
                    Coordinate::Rel => {
                        if let Some((px, py)) = self.cursor.as_mut() {
                            *px += x;
                            *py += y;
                        }
                        x.hypot(y)
                    }
                };
                self.distance += distance;
                (
                    ActivityMetric::Movement,
                    self.distance.round() as u64 - self.totals[ActivityMetric::Movement],
                )
            }
            Token::Scroll(amount, _) => (
                ActivityMetric::Scroll,
                u64::from(amount.unsigned_abs()) * SCROLL_PIXELS_PER_UNIT,
            ),
            _ => return,
        };
        if amount == 0 {
            return;
        }
        self.totals[metric] += amount;
        self.last_event_second = self.last_event_second.max(second);
        self.seconds.entry(second).or_default()[metric] += amount;
    }

    pub fn timeline(&self, elapsed: u64) -> Timeline {
        let end = elapsed.max(self.last_event_second);
        let count = end.clamp(1, MAX_INTERVALS);
        let interval_seconds = end as f64 / count as f64;
        let mut samples: Vec<_> = (1..=count)
            .map(|index| (index as f64 * interval_seconds, Counts::default()))
            .collect();
        for (second, counts) in &self.seconds {
            let index = if end == 0 {
                0
            } else {
                ((*second as u128 * count as u128 / end as u128) as usize).min(samples.len() - 1)
            };
            for metric in ActivityMetric::ALL {
                samples[index].1[metric] += counts[metric];
            }
        }
        Timeline {
            interval_seconds,
            samples,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monkey::model::{Axis, Button, Key};

    #[test]
    fn includes_first_absolute_move_from_start_position() {
        let mut activity = Activity::with_cursor((100, 100));
        activity.record(0, &Token::MoveMouse(400, 500, Coordinate::Abs));
        assert_eq!(activity.totals[ActivityMetric::Movement], 500);
        assert_eq!(
            activity.timeline(1).samples[0].1[ActivityMetric::Movement],
            500
        );

        activity.record(1, &Token::MoveMouse(403, 504, Coordinate::Abs));
        assert_eq!(activity.totals[ActivityMetric::Movement], 505);

        let mut next_run = Activity::with_cursor((403, 504));
        next_run.record(0, &Token::MoveMouse(400, 500, Coordinate::Abs));
        assert_eq!(next_run.totals[ActivityMetric::Movement], 5);
    }

    #[test]
    fn ignores_releases_and_counts_pixels_instead_of_commands() {
        let mut activity = Activity::default();
        for token in [
            Token::Key(Key::Unicode('a'), Direction::Press),
            Token::Key(Key::Unicode('a'), Direction::Release),
            Token::Raw(30, Direction::Click),
            Token::Text("аб".into()),
            Token::Button(Button::Left, Direction::Click),
            Token::Button(Button::Left, Direction::Release),
            Token::MoveMouse(100, 100, Coordinate::Abs),
            Token::MoveMouse(103, 104, Coordinate::Abs),
            Token::MoveMouse(0, 0, Coordinate::Rel),
            Token::MoveMouse(103, 104, Coordinate::Abs),
            Token::Scroll(0, Axis::Vertical),
            Token::Scroll(-3, Axis::Vertical),
        ] {
            activity.record(0, &token);
        }
        assert_eq!(activity.totals[ActivityMetric::Keyboard], 4);
        assert_eq!(activity.totals[ActivityMetric::Clicks], 1);
        assert_eq!(activity.totals[ActivityMetric::Movement], 5);
        assert_eq!(activity.totals[ActivityMetric::Scroll], 90);
        assert_eq!(activity.timeline(0).samples[0].1, activity.totals);
    }

    #[test]
    fn boundaries_never_double_count_and_keep_early_events() {
        let mut activity = Activity::default();
        for second in [0, 9, 10, 59, 60] {
            activity.record(second, &Token::Button(Button::Left, Direction::Click));
        }
        let timeline = activity.timeline(60);
        assert_eq!(timeline.interval_seconds, 10.0);
        assert_eq!(timeline.samples[0].1[ActivityMetric::Clicks], 2);
        assert_eq!(timeline.samples[1].1[ActivityMetric::Clicks], 1);
        assert_eq!(timeline.samples[5].1[ActivityMetric::Clicks], 2);
        assert_eq!(
            timeline
                .samples
                .iter()
                .map(|(_, c)| c[ActivityMetric::Clicks])
                .sum::<u64>(),
            5
        );
    }

    #[test]
    fn divides_uneven_duration_equally_without_losing_events() {
        let mut activity = Activity::default();
        for second in 0..=47 {
            activity.record(second, &Token::Button(Button::Left, Direction::Click));
        }
        let timeline = activity.timeline(47);
        assert_eq!(timeline.samples.len(), 6);
        for (index, (end, _)) in timeline.samples.iter().enumerate() {
            assert!((*end - (index + 1) as f64 * 47.0 / 6.0).abs() < 1e-10);
        }
        assert_eq!(
            timeline
                .samples
                .iter()
                .map(|(_, c)| c[ActivityMetric::Clicks])
                .sum::<u64>(),
            48
        );
    }

    #[test]
    fn long_run_is_compact_without_losing_totals() {
        let mut activity = Activity::default();
        for second in 0..10_000 {
            activity.record(second, &Token::Scroll(1, Axis::Vertical));
        }
        let timeline = activity.timeline(9_999);
        assert_eq!(timeline.samples.len(), 6);
        assert_eq!(activity.seconds.len(), 10_000);
        assert_eq!(
            timeline
                .samples
                .iter()
                .map(|(_, c)| c[ActivityMetric::Scroll])
                .sum::<u64>(),
            300_000
        );
        assert_eq!(timeline.samples.last().unwrap().0, 9_999.0);
    }

    #[test]
    fn relative_moves_update_position_and_preserve_fractional_distance() {
        let mut activity = Activity::default();
        for token in [
            Token::MoveMouse(0, 0, Coordinate::Abs),
            Token::MoveMouse(3, 4, Coordinate::Rel),
            Token::MoveMouse(3, 4, Coordinate::Abs),
            Token::MoveMouse(1, 1, Coordinate::Rel),
            Token::MoveMouse(1, 1, Coordinate::Rel),
        ] {
            activity.record(0, &token);
        }
        assert_eq!(activity.totals[ActivityMetric::Movement], 8);
        let fresh = Activity::default();
        assert_eq!(fresh.totals, Counts::default());
        assert_eq!(fresh.timeline(0).samples, vec![(0.0, Counts::default())]);
    }
}
