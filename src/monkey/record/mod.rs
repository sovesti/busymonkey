mod keycodes;
#[cfg(feature = "desktop")]
pub(crate) mod rdev;
pub(crate) mod running;
pub(crate) mod script;
pub(crate) mod storage;
#[cfg(test)]
mod test;
pub(crate) mod text;

use std::pin::Pin;
use std::sync::Arc;

use dioxus::hooks::use_context;
use dioxus::prelude::*;
use tokio_stream::{Stream, StreamExt};

use crate::monkey::model::TimedToken;
use crate::monkey::record::storage::RecordingStorage;

pub fn use_input_channel_provider() {
    desktop! {
        use crate::client::desktop::browser::BrowserChannel;
        let browser = use_context::<BrowserChannel>();
        use_context_provider(|| {
            Arc::new((rdev::RdevInputChannel::start(), browser)) as DynInputChannel
        });
    }
}

pub fn use_input_channel() -> DynInputChannel {
    use_context()
}

pub type DynInputChannel = Arc<dyn InputChannel>;
pub type DynTokenStream = Pin<Box<dyn Stream<Item = anyhow::Result<TimedToken>>>>;

pub trait InputChannel {
    fn subscribe(&self) -> DynTokenStream;
}

impl<A: InputChannel, B: InputChannel> InputChannel for (A, B) {
    fn subscribe(&self) -> DynTokenStream {
        Box::pin(self.0.subscribe().merge(self.1.subscribe()))
    }
}

pub fn use_recording<R: RecordingStorage>() -> Action<(R,), ()> {
    let channel = use_input_channel();
    use_action(move |storage| record_channel(storage, channel.clone()))
}

pub async fn record_channel<R: RecordingStorage>(
    mut storage: R,
    channel: DynInputChannel,
) -> anyhow::Result<()> {
    let mut subscription = channel.subscribe();
    while storage.active()
        && let Some(next) = subscription.next().await
    {
        if !storage.active() {
            break;
        }
        storage.add(next);
    }
    storage.finish();
    Ok(())
}
