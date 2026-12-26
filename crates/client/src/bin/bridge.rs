//! Ponte de DESENVOLVIMENTO: expõe o núcleo por WebSocket em 127.0.0.1 para o navegador e o Playwright.
//! Cada conexão recebe sua própria sessão simulada, com banco em memória. Não entra no app distribuído.
use futures_util::{SinkExt, StreamExt};
use limiar_client::{
    integration::mock::MockProvider,
    session::{Request, Session},
    storage::Storage,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{env, error::Error, sync::Arc};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;

#[derive(Deserialize)]
struct Call {
    id: u64,
    request: Value,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr = env::var("LIMIAR_BRIDGE").unwrap_or_else(|_| "127.0.0.1:1421".into());
    let speed = env::var("LIMIAR_SPEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let listener = TcpListener::bind(&addr).await?;
    println!("ponte em ws://{addr}");
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = serve(stream, speed).await {
                eprintln!("conexão encerrada: {e}");
            }
        });
    }
}

async fn serve(stream: TcpStream, speed: u32) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut socket = tokio_tungstenite::accept_async(stream).await?;
    let session = Session::start(Arc::new(MockProvider::new(42, speed)), Storage::in_memory()?);
    let mut view = session.subscribe();
    loop {
        let reply = tokio::select! {
            changed = view.changed() => {
                changed?;
                json!({ "view": &*view.borrow_and_update() })
            }
            message = socket.next() => {
                let Some(message) = message else { return Ok(()) };
                let Message::Text(text) = message? else { continue };
                let call: Call = serde_json::from_str(&text)?;
                let result = match serde_json::from_value::<Request>(call.request) {
                    Ok(request) => session.handle(request).await.map_err(|e| json!(e)),
                    Err(e) => Err(json!({ "code": "invalid", "message": e.to_string() })),
                };
                match result {
                    Ok(value) => json!({ "id": call.id, "ok": value }),
                    Err(error) => json!({ "id": call.id, "error": error }),
                }
            }
        };
        socket.send(Message::text(reply.to_string())).await?;
    }
}
