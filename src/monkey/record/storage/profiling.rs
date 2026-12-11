use std::iter::Sum;
use std::ops::{Add, Sub};
use std::time::Duration;

use dioxus::prelude::*;

use crate::monkey::model::{Coordinate, TimedToken, Token};
use crate::monkey::record::storage::RecordingStorage;
use crate::monkey::script;
use crate::monkey::script::util::vector::Vector;

#[derive(Clone, Store)]
pub struct Profile<S> {
    delegate: S,
    speeds: Vec<TimedSpeed>,
    position: Option<TimedPosition>,
}

impl<S: RecordingStorage> RecordingStorage for Profile<S> {
    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        match token {
            Ok(next) => self.maybe_measure_speed(next),
            Err(err) => self.delegate.add(Err(err)),
        }
    }

    fn active(&self) -> bool {
        self.delegate.active()
    }

    fn finish(&mut self) {}
}

impl<S: RecordingStorage> Profile<S> {
    pub fn new(delegate: S) -> Self {
        Self {
            delegate,
            speeds: vec![],
            position: None,
        }
    }

    pub fn average_speed(&self) -> Option<(f32, f32)> {
        let accelerations: Vec<f32> = self
            .speeds
            .iter()
            .zip(self.speeds.iter().skip(1))
            .filter_map(|(prev, next)| prev.acceleration(*next))
            .collect();
        Some((
            average(self.speeds.iter().map(|s| s.speed))?,
            average(accelerations.into_iter())?,
        ))
    }

    #[cfg(test)]
    pub fn delegate(&self) -> &S {
        &self.delegate
    }

    fn maybe_measure_speed(&mut self, next: TimedToken) {
        if let Some(next) = TimedPosition::new(&next) {
            self.measure_speed(next);
        }
        self.delegate.add(Ok(next));
    }

    fn measure_speed(&mut self, next: TimedPosition) {
        self.maybe_record(next);
        let _ = self.position.insert(next);
    }

    fn maybe_record(&mut self, next: TimedPosition) -> Option<()> {
        self.speeds.push(self.position?.speed(next)?);
        Some(())
    }
}

fn average(iter: impl Iterator<Item = f32>) -> Option<f32> {
    let v = iter.collect::<Vec<_>>();
    (!v.is_empty()).then_some(())?;
    Some(v.iter().sum::<f32>() / v.len() as f32)
}

#[derive(Clone, Copy)]
struct TimedPosition {
    timestamp: Duration,
    position: Vector,
}

impl TimedPosition {
    fn new(token: &TimedToken) -> Option<Self> {
        if let &Token::MoveMouse(x, y, Coordinate::Abs) = token.token() {
            Some(Self {
                timestamp: token.timestamp(),
                position: Vector::from_coords((x, y)),
            })
        } else {
            None
        }
    }

    fn speed(&self, other: Self) -> Option<TimedSpeed> {
        Some(TimedSpeed::new(
            self.timestamp,
            derivative(
                (self.position - other.position).len(),
                self.timestamp,
                other.timestamp,
            )?,
        ))
    }
}

#[derive(Clone, Copy)]
struct TimedSpeed {
    timestamp: Duration,
    speed: f32,
}

impl TimedSpeed {
    fn new(timestamp: Duration, speed: f32) -> Self {
        Self { timestamp, speed }
    }

    fn acceleration(&self, other: Self) -> Option<f32> {
        derivative(
            (other.speed - self.speed).abs(),
            self.timestamp,
            other.timestamp,
        )
    }
}

fn derivative(diff: f32, begin: Duration, end: Duration) -> Option<f32> {
    if end < begin || end - begin > Duration::from_millis(100) {
        None
    } else {
        Some(diff / (end - begin).as_secs_f32())
    }
}
