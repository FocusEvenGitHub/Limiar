//! Ponte de DESENVOLVIMENTO: expõe o núcleo por WebSocket em 127.0.0.1 para o navegador e o Playwright.
//! Conexões com o mesmo `?world=nome` são janelas do mesmo mundo, que dura até a ponte parar. Sem o nome, o mundo é só
//! da conexão. O banco fica em memória. Não entra no app distribuído.
use futures_util::{SinkExt, StreamExt};
use limiar_client::{
    core::AppError,
    session::{Request, Session},
    storage::Storage,
    world::World,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    error::Error,
    sync::{Arc, Mutex},
};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::{
    Message,
    handshake::server::{ErrorResponse, Request as Handshake, Response},
};

type Worlds = Arc<Mutex<HashMap<String, Arc<World>>>>;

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
    let worlds = Worlds::default();
    println!("ponte em ws://{addr}");
    loop {
        let (stream, _) = listener.accept().await?;
        let worlds = worlds.clone();
        tokio::spawn(async move {
            if let Err(e) = serve(stream, speed, &worlds).await {
                eprintln!("conexão encerrada: {e}");
            }
        });
    }
}

fn world(name: Option<String>, speed: u32, worlds: &Worlds) -> Result<Arc<World>, AppError> {
    let new = || Ok(World::start(Storage::in_memory()?, 42, speed));
    let Some(name) = name else { return new() };
    let mut worlds = worlds.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(world) = worlds.get(&name) {
        return Ok(world.clone());
    }
    let world = new()?;
    worlds.insert(name, world.clone());
    Ok(world)
}

async fn serve(stream: TcpStream, speed: u32, worlds: &Worlds) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut name = None;
    #[allow(clippy::result_large_err)] // assinatura exigida pela biblioteca
    let read_name = |request: &Handshake, response: Response| -> Result<Response, ErrorResponse> {
        name = request.uri().query().and_then(|q| q.strip_prefix("world=")).map(Into::into);
        Ok(response)
    };
    let mut socket = tokio_tungstenite::accept_hdr_async(stream, read_name).await?;
    let session = Session::new(world(name, speed, worlds)?);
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
