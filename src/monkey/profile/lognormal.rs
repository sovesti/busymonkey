use std::time::Duration;

use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, LogNormal, Normal};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct LogNormalProfile {
    pub scale: f32,
}

impl LogNormalProfile {
    fn new(scale: f32) -> Self {
        Self { scale }
    }

    // mode = e^(mu - sigma^2)
    // median = e^mu
    // => sigma^2 = ln (median / mode)
    pub fn from_mode_median(mode: f32, median: f32) -> Option<Self> {
        Some(Self::new(
            Some((median / mode).ln().sqrt()).filter(|s| s.is_normal())?,
        ))
    }

    pub fn average(iter: impl Iterator<Item = Self>) -> Option<Self> {
        let (sum, len) = iter.fold((0.0, 0.0), add_square);
        if len > 0.0 {
            Some(Self::new((sum / len).sqrt()))
        } else {
            None
        }
    }

    pub fn distribution(&self, duration: Duration, accuracy: f64) -> LogNormal {
        LogNormal::new(self.location(duration, accuracy), self.scale as f64).unwrap()
    }

    fn location(&self, duration: Duration, accuracy: f64) -> f64 {
        duration.as_secs_f64().ln()
            - Normal::new(0.0, self.scale as f64)
                .unwrap()
                .inverse_cdf(accuracy)
    }
}

fn add_square((sum, len): (f32, f32), next: LogNormalProfile) -> (f32, f32) {
    (sum + next.scale * next.scale, len + 1.0)
}

impl Default for LogNormalProfile {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}
