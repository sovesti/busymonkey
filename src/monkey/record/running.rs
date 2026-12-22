use dioxus::prelude::*;

use super::script::RecordedScript;
use super::storage::{
    RecordingStorage,
    linear::{Linear, LinearStoreExt},
    profiling::{Profile, ProfileStoreExt},
    stoppable::{Stoppable, StoppableStoreExt},
    truncate::{TruncateMoves, TruncateMovesStoreExt},
};
use crate::monkey::model::TimedToken;
use crate::monkey::profile::CalculateUserProfile;

#[derive(Clone, Copy)]
pub struct RunningScriptRecording {
    name: Signal<String>,
    storage: Store<Stoppable<Profile<TruncateMoves<Linear>>>>,
}

impl RunningScriptRecording {
    pub fn new(name: Signal<String>, stopped: ReadSignal<bool>) -> Self {
        Self {
            name,
            storage: Store::new(Stoppable::new(
                Profile::new(TruncateMoves::new(Linear::new())),
                stopped,
            )),
        }
    }

    pub fn finish(&self) -> RecordedScript {
        RecordedScript::new(
            (self.name)(),
            self.storage.delegate().delegate().delegate().all()()
                .into_iter()
                .map(|t| t.token().clone())
                .collect(),
        )
    }

    pub fn profile(&self) -> impl CalculateUserProfile {
        self.storage.delegate()()
    }

    pub fn tokens(self) -> Store<Vec<TimedToken>> {
        self.storage.delegate().delegate().delegate().all().into()
    }
}

impl RecordingStorage for RunningScriptRecording {
    fn reset(&mut self) {
        self.storage.write().reset();
    }

    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        self.storage.write().add(token);
    }

    fn active(&self) -> bool {
        self.storage.read().active()
    }

    fn finish(&mut self) {
        self.storage.write().finish();
    }
}
