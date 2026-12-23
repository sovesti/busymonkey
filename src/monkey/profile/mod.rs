pub(crate) mod lognormal;
pub(crate) mod typing;

use std::time::Duration;

use anyhow::Context;
use dioxus::logger::tracing::error;
use serde::{Deserialize, Serialize};

use crate::monkey::profile::lognormal::LogNormalProfile;
use crate::monkey::profile::typing::TypingProfile;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MonkeyProfile {
    user: UserProfile,
}

impl MonkeyProfile {
    pub fn calculate_user_profile(&mut self, fresh: &impl CalculateUserProfile) {
        match fresh
            .calculate()
            .context("failed to calculate user profile")
        {
            Ok(fresh) => self.user = fresh,
            Err(err) => error!("{err:?}"),
        };
    }

    pub fn user_profile(&self) -> &UserProfile {
        &self.user
    }
}

pub trait CalculateUserProfile {
    fn calculate(&self) -> anyhow::Result<UserProfile>;
}

impl CalculateUserProfile for UserProfile {
    fn calculate(&self) -> anyhow::Result<UserProfile> {
        Ok(self.clone())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserProfile {
    pub speed: f32,        // px/s
    pub acceleration: f32, // px/s^2
    pub rate: Duration,
    pub lognorm: LogNormalProfile,
    #[serde(default)]
    pub typing: TypingProfile,
}

impl UserProfile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_average(&mut self, speed: f32, acceleration: f32) -> &mut Self {
        self.speed = speed;
        self.acceleration = acceleration;
        self
    }

    pub fn with_polling_rate(&mut self, rate: Duration) -> &mut Self {
        self.rate = rate;
        self
    }

    pub fn with_lognorm(&mut self, lognorm: LogNormalProfile) -> &mut Self {
        self.lognorm = lognorm;
        self
    }

    pub fn with_typing(&mut self, typing: TypingProfile) -> &mut Self {
        self.typing = typing;
        self
    }
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            speed: 500.0,
            acceleration: 2000.0,
            rate: Duration::from_millis(10),
            lognorm: LogNormalProfile::default(),
            typing: TypingProfile::default(),
        }
    }
}
