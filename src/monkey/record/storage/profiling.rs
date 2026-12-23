use std::time::Duration;

use dioxus::prelude::*;

use crate::monkey::model::TimedToken;
use crate::monkey::profile::typing::TypingSamples;
use crate::monkey::profile::{CalculateUserProfile, UserProfile};
use crate::monkey::record::storage::RecordingStorage;

use super::trajectory::{TimedPosition, Trajectories};

#[derive(Clone, Store)]
pub struct Profile<S> {
    delegate: S,
    positions: Vec<TimedPosition>,
    typing: TypingSamples,
}

impl<S: RecordingStorage> RecordingStorage for Profile<S> {
    fn reset(&mut self) {
        self.delegate.reset();
        self.positions.clear();
        self.typing.clear();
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
            typing: TypingSamples::default(),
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
        self.typing.add(&next);
        self.delegate.add(Ok(next));
    }
}

impl<S: RecordingStorage> CalculateUserProfile for Profile<S> {
    fn calculate(&self) -> anyhow::Result<UserProfile> {
        dump_typing(&self.typing);
        let mut profile = Trajectories::from_positions(&self.positions).calculate()?;
        profile.with_typing(self.typing.fit());
        Ok(profile)
    }
}

/// Env var with a CSV path: key events of a recording are written there when
/// the profile is calculated, for `tools/typing_plots`
pub const TYPING_DUMP_ENV: &str = "BUSYMONKEY_TYPING_DUMP";

fn dump_typing(typing: &TypingSamples) {
    #[cfg(not(feature = "web"))]
    if let Ok(path) = std::env::var(TYPING_DUMP_ENV) {
        use dioxus::logger::tracing;
        match crate::monkey::profile::typing::write_events_csv(typing.events(), &path) {
            Ok(()) => tracing::info!("typing events written to {path}"),
            Err(err) => tracing::error!("failed to write typing events to {path}: {err:?}"),
        }
    }
}
