use std::fmt::Debug;

use super::dioxus_stores;
use dioxus::stores::Store;
use tokio::sync::broadcast::Sender;
use tracing_subscriber::Registry;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::{Layer, layer};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "desktop", derive(Store))]
pub struct Logged {
    pub sender: Sender<String>,
}

impl Logged {
    pub fn new(sender: Sender<String>) -> Self {
        Self { sender }
    }

    fn filter(buf: &[u8]) -> String {
        strip_ansi_escapes::strip_str(str::from_utf8(buf).unwrap_or_default())
    }
}

impl std::io::Write for Logged {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self.sender.send(Self::filter(buf)) {
            Ok(_) => (),
            Err(e) => println!("error: {e}"),
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn logging() -> Logged {
    let (sender, _receiver) = tokio::sync::broadcast::channel(128);
    let logs = Logged::new(sender.clone());
    let logs_clone = logs.clone();
    let registry = Registry::default();
    let buffer_layer = layer()
        .with_ansi(false)
        .with_writer(move || logs_clone.clone());
    registry
        .with(Layer::default())
        .with(LevelFilter::INFO)
        .with(buffer_layer)
        .init();
    logs
}
