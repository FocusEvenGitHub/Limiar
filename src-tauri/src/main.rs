//! Janela do Limiar. Só traduz entre o Tauri e o núcleo; regra de jogo fica em `limiar-client`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analytics;
mod art;

use limiar_client::{
    core::{AppError, Phase, now_ms},
    session::{Request, Session},
    storage::{self, Storage},
    world::World,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::Instant,
};
use tauri::{
    AppHandle, Emitter, Manager, State, UserAttentionType, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

/// Milissegundos entre o início do processo e a primeira tela pronta.
struct Startup {
    began: Instant,
    ready_ms: OnceLock<u64>,
}

/// Uma `Session` por janela, pelo rótulo dela. Fechar a janela solta a sessão, que fecha a conta.
struct Windows {
    world: Arc<World>,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    /// Trava de instância: vale enquanto o arquivo estiver aberto.
    _lock: File,
}

impl Windows {
    fn sessions(&self) -> MutexGuard<'_, HashMap<String, Arc<Session>>> {
        self.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[tauri::command]
async fn request(
    request: Request,
    windows: State<'_, Windows>,
    window: WebviewWindow,
) -> Result<Value, AppError> {
    let session = windows
        .sessions()
        .get(window.label())
        .cloned()
        .ok_or_else(|| AppError::unavailable("Esta janela está sendo fechada."))?;
    // Entrar, sair e salvar ajustes trocam os ajustes que valem nesta janela.
    let settings = matches!(
        request,
        Request::SaveSettings { .. }
            | Request::SignUp { .. }
            | Request::SignIn { .. }
            | Request::SignOut
            | Request::DeleteAccount { .. }
    );
    let value = session.handle(request).await?;
    if settings {
        window
            .set_fullscreen(session.settings()?.fullscreen)
            .map_err(|e| AppError::unavailable(format!("Não foi possível mudar o modo de tela: {e}")))?;
    }
    Ok(value)
}

/// "Abrir outra conta". Assíncrono porque criar janela em comando síncrono trava no Windows.
#[tauri::command]
async fn open_window(app: AppHandle) -> Result<(), AppError> {
    open(&app, &format!("account-{}", now_ms()))
        .map_err(|e| AppError::unavailable(format!("Não foi possível abrir a janela: {e}")))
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

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn Error>> {
    let data = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data)?;
    let database = data.join("limiar.db");
    // Duas instâncias sobre o mesmo banco teriam dois mundos: a segunda só avisa, em uma janela sem núcleo.
    let lock = match storage::lock(&database) {
        Ok(lock) => lock,
        Err(e) => {
            eprintln!("{e}");
            WebviewWindowBuilder::new(app, "busy", WebviewUrl::App("aberto.html".into()))
                .title("Limiar")
                .inner_size(460.0, 220.0)
                .resizable(false)
                .center()
                .build()?;
            return Ok(());
        }
    };
    let storage = Storage::open_or_memory(&database)?;
    let world = tauri::async_runtime::block_on(async { World::start(storage, now_ms(), 1) });
    app.manage(Windows { world, sessions: Mutex::default(), _lock: lock });
    open(app.handle(), "main")
}

/// Cria uma janela com a sua sessão. A sessão vem antes: a interface já a encontra ao carregar.
fn open(app: &AppHandle, label: &str) -> Result<(), Box<dyn Error>> {
    let windows = app.state::<Windows>();
    let session = Arc::new(Session::new(windows.world.clone()));
    let mut view = session.subscribe();
    let fullscreen = session.settings().is_ok_and(|s| s.fullscreen);
    let current = Arc::downgrade(&session);
    windows.sessions().insert(label.into(), session);

    let mut config = app.config().app.windows.first().ok_or("janela ausente em tauri.conf.json")?.clone();
    config.label = label.into();
    config.fullscreen = fullscreen;
    let window = match WebviewWindowBuilder::from_config(app, &config).and_then(|b| b.build()) {
        Ok(window) => window,
        Err(e) => {
            windows.sessions().remove(label);
            return Err(e.into());
        }
    };
    let (handle, key) = (app.clone(), label.to_owned());
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            handle.state::<Windows>().sessions().remove(&key);
        }
    });
    tauri::async_runtime::spawn(async move {
        let mut alerted = false;
        while view.changed().await.is_ok() {
            let state = view.borrow_and_update().clone();
            let found = matches!(state.phase, Phase::ReadyCheck(_));
            let wanted = || current.upgrade().is_some_and(|s| s.settings().is_ok_and(|s| s.match_alert));
            if found && !alerted && wanted() {
                let _ = window.request_user_attention(Some(UserAttentionType::Critical));
            }
            alerted = found;
            // Só a janela dona recebe o estado da conta.
            let _ = window.emit_to(window.label(), "view", json!(state));
        }
    });
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    tauri::Builder::default()
        .manage(Startup { began: Instant::now(), ready_ms: OnceLock::new() })
        .manage(art::Art::new()?)
        .manage(analytics::Gateway::new()?)
        .register_asynchronous_uri_scheme_protocol("art", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                responder.respond(art::respond(&app, request.uri().path()).await);
            });
        })
        .invoke_handler(tauri::generate_handler![request, ready, open_window, analytics::analytics])
        .setup(setup)
        .run(tauri::generate_context!())?;
    Ok(())
}
