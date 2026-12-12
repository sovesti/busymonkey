use std::time::Duration;

use crate::monkey::profile::{MonkeyProfile, UserProfile};

const REACTION_TIME_DEFAULT: Duration = Duration::from_millis(250);

const POLL_RATE_DEFAILT: Duration = Duration::from_millis(2);
const POLL_JITTER_DEFAULT: Duration = Duration::from_micros(100);

const TIME_TO_MAX_SPEED: Duration = Duration::from_millis(500);
const MAX_SPEED_DEFAULT: f32 = 1000f32;
const MOUSE_POS_JITTER_DEFAUL: i32 = 0;

#[derive(Clone, Copy)]
pub struct PollCfg {
    pub rate: Duration,
    pub jitter: Duration,
}

impl Default for PollCfg {
    fn default() -> Self {
        Self { rate: POLL_JITTER_DEFAULT, jitter: POLL_JITTER_DEFAULT }
    }
}

#[derive(Clone, Copy)]
pub struct MouseCfg {
    pub max_speed: f32, // px/s
    pub avg_speed: f32, // px/s
    pub jitter: i32, // px, distance to actual position
}

impl Default for MouseCfg {
    fn default() -> Self {
        Self { max_speed: MAX_SPEED_DEFAULT, avg_speed: MAX_SPEED_DEFAULT / 2.0, jitter: 0 }
    }
}

/// User metrics needed for personalized activity simulation
///
/// User struct is to be build with a fluent builder `UserBuilder`, as
/// additional fields may be added
#[non_exhaustive]
#[derive(Clone, Copy)]
pub struct UserCfg {
    pub reaction_time: Duration,
    pub poll: PollCfg,
    pub mouse: MouseCfg,
}

impl UserCfg {
    pub fn from_profile(profile: MonkeyProfile) -> Self {
        Self {
            reaction_time: REACTION_TIME_DEFAULT,
            poll: PollCfg::default(),
            mouse: MouseCfg::default(),
        }
    }

    pub fn max_acceleration(&self) -> f32 {
        self.mouse.max_speed / TIME_TO_MAX_SPEED.as_secs_f32()
    }
}
