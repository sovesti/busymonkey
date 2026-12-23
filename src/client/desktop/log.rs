use std::fmt::Debug;

use crate::monkey::log::LogMessage;

use super::dioxus_stores;
use dioxus::logger::tracing::field::Field;
use dioxus::logger::tracing::{Event, Subscriber};
use tokio::sync::broadcast::{Receiver, Sender};
use tracing_subscriber::field::Visit;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, Registry, fmt};

#[derive(Debug, Clone)]
pub struct Logged {
    sender: Sender<LogMessage>,
}

impl Logged {
    pub fn new(sender: Sender<LogMessage>) -> Self {
        Self { sender }
    }

    pub fn subscribe(&self) -> Receiver<LogMessage> {
        self.sender.subscribe()
    }
}

struct SendLog<'a> {
    sender: &'a Sender<LogMessage>,
}

impl<'a> SendLog<'a> {
    fn new(sender: &'a Sender<LogMessage>) -> Self {
        Self { sender }
    }
}

impl<'a> Visit for SendLog<'a> {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "msg"
            && let Ok(parsed) = serde_json::from_str(value)
        {
            let _ = self.sender.send(parsed);
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {}
}

impl<S: Subscriber> Layer<S> for Logged {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        event.record(&mut SendLog::new(&self.sender));
    }
}

pub fn logging() -> Logged {
    let (sender, _receiver) = tokio::sync::broadcast::channel(128);
    let logs = Logged::new(sender.clone());
    Registry::default()
        .with(fmt::Layer::default().with_filter(LevelFilter::INFO))
        .with(logs.clone().with_filter(LevelFilter::TRACE))
        .init();
    logs
}
