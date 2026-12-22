use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use anyhow::Context;
use axum::{
    Router,
    extract::{State, WebSocketUpgrade, ws::Message},
    response::Response,
    routing::get,
};
use dioxus::prelude::{error, use_context_provider, use_future};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::monkey::model::{RecordedToken, TimedToken};
use crate::monkey::record::{DynTokenStream, InputChannel};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum BrowserMessage {
    Click {
        selector: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        timestamp: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        position: Option<(i32, i32)>,
    },
    Coordinates {
        selector: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<u64>,
        #[serde(flatten)]
        result: CoordinateResult,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CoordinateResult {
    Success { x: i32, y: i32 },
    Error { error: String },
}

#[derive(Clone)]
pub struct BrowserChannel {
    to_extension: broadcast::Sender<BrowserMessage>,
    from_extension: broadcast::Sender<BrowserMessage>,
}

impl BrowserChannel {
    pub fn subscribe(&self) -> broadcast::Receiver<BrowserMessage> {
        self.from_extension.subscribe()
    }

    pub async fn get_coordinates(&self, selector: &str) -> anyhow::Result<(i32, i32)> {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let mut incoming = self.subscribe();
        self.to_extension
            .send(BrowserMessage::Click {
                selector: selector.to_owned(),
                id: Some(id),
                timestamp: None,
                position: None,
            })
            .context("browser extension is not connected")?;

        tokio::time::timeout(Duration::from_secs(3), async {
            loop {
                if let BrowserMessage::Coordinates {
                    id: Some(response_id),
                    result,
                    ..
                } = incoming.recv().await?
                    && response_id == id
                {
                    return match result {
                        CoordinateResult::Success { x, y } => Ok((x, y)),
                        CoordinateResult::Error { error } => Err(anyhow::Error::msg(error)),
                    };
                }
            }
        })
        .await
        .context("timed out waiting for browser coordinates")?
    }
}

impl InputChannel for BrowserChannel {
    fn subscribe(&self) -> DynTokenStream {
        Box::pin(
            BroadcastStream::new(self.subscribe()).filter_map(|message| match message {
                Ok(BrowserMessage::Click {
                    selector,
                    timestamp,
                    position,
                    id: None,
                }) => {
                    let time = timestamp
                        .map(Duration::from_millis)
                        .unwrap_or_else(|| UNIX_EPOCH.elapsed().unwrap_or_default());
                    let mut click = TimedToken::new(time, RecordedToken::BrowserClick { selector });
                    click.click_position = position;
                    Some(Ok(click))
                }
                Ok(_) => None,
                Err(err) => Some(Err(err.into())),
            }),
        )
    }
}

pub fn use_browser() {
    let channel = use_context_provider(|| BrowserChannel {
        to_extension: broadcast::channel(32).0,
        from_extension: broadcast::channel(32).0,
    });
    use_future(move || {
        let channel = channel.clone();
        async move {
            if let Err(err) = serve(channel).await {
                error!("error initialising server for communication with extension: {err:?}")
            }
        }
    });
}

async fn serve(channel: BrowserChannel) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:17845").await?;
    axum::serve(
        listener,
        Router::new().route("/ws", get(connect)).with_state(channel),
    )
    .await?;
    Ok(())
}

async fn connect(State(channel): State<BrowserChannel>, ws: WebSocketUpgrade) -> Response {
    let mut outgoing = channel.to_extension.subscribe();
    ws.on_upgrade(|mut socket| async move {
        let mut heartbeat = tokio::time::interval(Duration::from_secs(20));
        loop {
            let text = tokio::select! {
                frame = socket.recv() => {
                    match frame {
                        Some(Ok(Message::Text(text))) => {
                            if let Ok(message) = serde_json::from_str(&text) {
                                let _ = channel.from_extension.send(message);
                            }
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                        _ => {}
                    }
                    continue;
                }
                message = outgoing.recv() => {
                    let Ok(message) = message else { break };
                    let Ok(text) = serde_json::to_string(&message) else { break };
                    text
                }
                _ = heartbeat.tick() => String::new(),
            };
            if socket.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    })
}
