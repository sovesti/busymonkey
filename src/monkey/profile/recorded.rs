use crate::monkey::model::TimedToken;
use crate::monkey::profile::CalculateUserProfile;
use crate::monkey::record::storage::RecordingStorage;
use crate::monkey::record::storage::profiling::Profile;

use super::UserProfile;

pub struct RecordedProfile<S>(pub Profile<S>);

impl<S: RecordingStorage> CalculateUserProfile for RecordedProfile<S> {
    fn calculate(&self) -> anyhow::Result<UserProfile> {
        Ok(self
            .0
            .average_speed()
            .map(|(s, a)| UserProfile::new(s, a))
            .unwrap_or_default())
    }
}
