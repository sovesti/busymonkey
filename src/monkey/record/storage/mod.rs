use dioxus::prelude::*;

use crate::monkey::model::TimedToken;

pub(crate) mod linear;
pub(crate) mod path_dump;
pub(crate) mod profiling;
pub(crate) mod stoppable;
pub(crate) mod trajectory;
pub(crate) mod truncate;

pub trait RecordingStorage: 'static {
    fn reset(&mut self);
    fn add(&mut self, token: anyhow::Result<TimedToken>);
    fn active(&self) -> bool;
    fn finish(&mut self) {}
}
