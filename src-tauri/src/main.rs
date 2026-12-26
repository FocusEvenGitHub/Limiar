//! Janela do Limiar. Só traduz entre o Tauri e o núcleo; regra de jogo fica em `limiar-client`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;

use limiar_client::{
    core::{AppError, Phase},
    integration::ClientProvider,
    session::{Request, Session},
    storage::Storage,
};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Arc, OnceLock},
    time::Instant,
};
use tauri::{Emitter, Manager, State, UserAttentionType, WebviewWindow};

/// Milissegundos entre o início do processo e a primeira tela pronta.
struct Startup {
    began: Instant,
    ready_ms: OnceLock<u64>,
}

#[tauri::command]
async fn request(
    request: Request,
    session: State<'_, Session>,
    window: WebviewWindow,
) -> Result<Value, AppError> {
    let fullscreen = match &request {
        Request::SaveSettings { settings } => Some(settings.fullscreen),
        _ => None,
    };
    let value = session.handle(request).await?;
    if let Some(on) = fullscreen {
        window
            .set_fullscreen(on)
            .map_err(|e| AppError::unavailable(format!("Não foi possível mudar o modo de tela: {e}")))?;
    }
    Ok(value)
}

/// A interface avisa que desenhou a primeira tela. Repetir (F5) mantém a primeira medida.
#[tauri::command]
fn ready(startup: State<'_, Startup>) -> u64 {
    *startup.ready_ms.get_or_init(|| {
        let ms = startup.began.elapsed().as_millis() as u64;
        println!("startup_ms={ms}");
        ms
    })
}

fn provider() -> Arc<dyn ClientProvider> {
    #[cfg(feature = "league")]
    if std::env::var("LIMIAR_PROVIDER").as_deref() == Ok("league") {
        return Arc::new(limiar_client::integration::league::LeagueProvider);
    }
    Arc::new(limiar_client::integration::mock::MockProvider::new(limiar_client::core::now_ms(), 1))
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn Error>> {
    let data = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data)?;
    // shortcut: sem banco, a sessão roda só em memória e o aviso vai para o stderr; mostrar na UI quando houver dados reais.
    let storage = Storage::open(&data.join("limiar.db")).or_else(|e| {
        eprintln!("banco local indisponível, usando memória: {e}");
        Storage::in_memory()
    })?;
    let session = tauri::async_runtime::block_on(async { Session::start(provider(), storage) });
    let window = app.get_webview_window("main").ok_or("janela principal ausente")?;
    if session.settings().is_ok_and(|s| s.fullscreen) {
        window.set_fullscreen(true)?;
    }

    let mut view = session.subscribe();
    app.manage(session);
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let mut alerted = false;
        while view.changed().await.is_ok() {
            let current = view.borrow_and_update().clone();
            let found = matches!(current.phase, Phase::ReadyCheck(_));
            if found && !alerted && handle.state::<Session>().settings().is_ok_and(|s| s.match_alert) {
                let _ = window.request_user_attention(Some(UserAttentionType::Critical));
            }
            alerted = found;
            let _ = handle.emit("view", json!(current));
        }
    });
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    tauri::Builder::default()
        .manage(Startup { began: Instant::now(), ready_ms: OnceLock::new() })
        .manage(art::Art::new()?)
        .register_asynchronous_uri_scheme_protocol("art", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                responder.respond(art::respond(&app, request.uri().path()).await);
            });
        })
        .invoke_handler(tauri::generate_handler![request, ready])
        .setup(setup)
        .run(tauri::generate_context!())?;
    Ok(())
}
