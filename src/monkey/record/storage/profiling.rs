use std::time::Duration;

use dioxus::prelude::*;

use crate::monkey::model::{Coordinate, TimedToken, Token};
use crate::monkey::record::storage::RecordingStorage;
use crate::monkey::script;
use crate::monkey::script::util::vector::Vector;

#[derive(Clone, Store)]
pub struct Profile<S> {
    delegate: S,
    speeds: Vec<f32>,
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

    pub fn average_speed(&self) -> Option<f32> {
        let speeds: Vec<f32> = self
            .speeds
            .iter()
            .copied()
            .filter(|&speed| speed > 100.0)
            .collect();
        if speeds.is_empty() {
            return None;
        }
        Some(speeds.iter().sum::<f32>() / (speeds.len() as f32))
    }

    #[cfg(test)]
    pub fn delegate(&self) -> &S {
        &self.delegate
    }

    fn maybe_measure_speed(&mut self, next: TimedToken) {
        if let Some(next) = TimedPosition::new(&next) {
            self.measure_speed(next.clone());
        }
        self.delegate.add(Ok(next));
    }

    fn measure_speed(&mut self, next: TimedPosition) {
        if let Some(prev) = self.position {
            self.speeds.push(next.speed(prev));
        }
        self.store(next);
    }

    fn store(&mut self, position: TimedPosition) {
        let _ = self.position.insert(position);
    }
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

    fn speed(&self, other: TimedPosition) -> f32 {
        (self.position - other.position).len() / (self.timestamp - other.timestamp).as_secs_f32()
    }
}
