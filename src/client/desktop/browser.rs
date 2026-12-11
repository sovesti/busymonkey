use std::time::Duration;

use axum::{
    Router,
    extract::{State, WebSocketUpgrade, ws::Message},
    response::Response,
    routing::get,
};
use dioxus::prelude::{error, use_context_provider, use_future};
use serde_json::Value;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct BrowserChannel {
    pub to_extension: broadcast::Sender<Value>,
    pub from_extension: broadcast::Sender<Value>,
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
                            if let Ok(value) = serde_json::from_str(&text) {
                                let _ = channel.from_extension.send(value);
                            }
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                        _ => {}
                    }
                    continue;
                }
                message = outgoing.recv() => {
                    let Ok(value) = message else { break };
                    value.to_string()
                }
                _ = heartbeat.tick() => String::new(),
            };
            if socket.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    })
}
