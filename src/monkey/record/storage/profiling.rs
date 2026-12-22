use std::time::Duration;

use dioxus::prelude::*;

use crate::monkey::model::TimedToken;
use crate::monkey::profile::{CalculateUserProfile, UserProfile};
use crate::monkey::record::storage::RecordingStorage;

use super::trajectory::{TimedPosition, Trajectories};

#[derive(Clone, Store)]
pub struct Profile<S> {
    delegate: S,
    positions: Vec<TimedPosition>,
}

impl<S: RecordingStorage> RecordingStorage for Profile<S> {
    fn reset(&mut self) {
        self.delegate.reset();
        self.positions.clear();
    }

    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        match token {
            Ok(next) => self.maybe_record_position(next),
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
            positions: vec![],
        }
    }

    #[cfg(test)]
    pub fn delegate(&self) -> &S {
        &self.delegate
    }

    fn maybe_record_position(&mut self, next: TimedToken) {
        if let Some(next) = TimedPosition::new(&next) {
            self.positions.push(next);
        }
        self.delegate.add(Ok(next));
    }
}

impl<S: RecordingStorage> CalculateUserProfile for Profile<S> {
    fn calculate(&self) -> anyhow::Result<UserProfile> {
        Trajectories::from_positions(&self.positions).calculate()
    }
}
