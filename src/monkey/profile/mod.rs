pub(crate) mod recorded;

use anyhow::Context;
use dioxus::logger::tracing::error;
use serde::{Deserialize, Serialize};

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
}

impl UserProfile {
    pub fn new(speed: f32, acceleration: f32) -> Self {
        Self {
            speed,
            acceleration,
        }
    }
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            speed: 500.0,
            acceleration: 2000.0,
        }
    }
}
