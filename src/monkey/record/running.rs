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
use crate::monkey::profile::recorded::RecordedProfile;

#[derive(Store)]
pub struct RunningScriptRecording {
    name: String,
    storage: Stoppable<Profile<TruncateMoves<Linear>>>,
}

impl RunningScriptRecording {
    pub fn new(name: String, stopped: ReadSignal<bool>) -> Self {
        Self {
            name,
            storage: Stoppable::new(Profile::new(TruncateMoves::new(Linear::new())), stopped),
        }
    }
}

#[store(pub)]
impl<Lens> Store<RunningScriptRecording, Lens> {
    fn finish(&self) -> RecordedScript {
        RecordedScript::new(
            self.name()(),
            self.storage().delegate().delegate().delegate().all()()
                .into_iter()
                .map(|t| t.token().clone())
                .collect(),
        )
    }

    fn profile(&self) -> impl CalculateUserProfile {
        RecordedProfile(self.storage().delegate()())
    }
}

impl RecordingStorage for RunningScriptRecording {
    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        self.storage.add(token);
    }

    fn active(&self) -> bool {
        self.storage.active()
    }
}
