use std::time::Duration;

use crate::monkey::profile::{
    MonkeyProfile, UserProfile, lognormal::LogNormalProfile, typing::TypingProfile,
};

const TIME_TO_MAX_SPEED: Duration = Duration::from_millis(500);
const REACTION_TIME_DEFAULT: Duration = Duration::from_millis(250);

/// User metrics needed for personalized activity simulation
///
/// User struct is to be build with a fluent builder `UserBuilder`, as
/// additional fields may be added
#[non_exhaustive]
#[derive(Clone, Copy)]
pub struct UserCfg {
    pub reaction_time: Duration,
    pub poll_rate: Duration,
    pub lognorm: LogNormalProfile,
    pub typing: TypingProfile,
    pub max_speed: f32, // mouse movement, px/s
    pub avg_speed: f32, // mouse movement, px/s
}

impl UserCfg {
    pub fn from_profile(profile: MonkeyProfile) -> Self {
        Self {
            reaction_time: REACTION_TIME_DEFAULT,
            poll_rate: profile.user_profile().rate,
            lognorm: profile.user_profile().lognorm,
            typing: profile.user_profile().typing,
            max_speed: profile.user_profile().speed * 2f32,
            avg_speed: profile.user_profile().speed,
        }
    }

    pub fn max_acceleration(&self) -> f32 {
        self.max_speed / TIME_TO_MAX_SPEED.as_secs_f32()
    }
}

impl Default for UserCfg {
    fn default() -> Self {
        Self::from_profile(MonkeyProfile::default())
    }
}
