use limiar_client::{
    champion_select::Step,
    core::{AppError, Command, Connection, Fault, Phase},
    gameflow::View,
    matchmaking::Mode,
    session::{Request, Session},
    social::{Presence, Relation},
    storage::Storage,
    world::World,
};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tokio::{sync::watch, time::timeout};

const PASSWORD: &str = "corr3ta-cavalo";

fn world() -> Arc<World> {
    World::start(Storage::in_memory().unwrap(), 7, 1)
}

struct App {
    session: Session,
    view: watch::Receiver<View>,
}

impl App {
    async fn new() -> Self {
        Self::enter(&world(), "signUp", "Ana").await
    }
    /// Uma janela do mundo, já com a conta aberta.
    async fn enter(world: &Arc<World>, how: &str, name: &str) -> Self {
        let mut app = Self::window(world);
        app.ask(json!({ "type": how, "name": name, "password": PASSWORD })).await.unwrap();
        app.until(|v| v.connection == Connection::Connected).await;
        app
    }
    fn window(world: &Arc<World>) -> Self {
        let session = Session::new(world.clone());
        let view = session.subscribe();
        Self { session, view }
    }
    /// O mesmo caminho da interface: JSON na entrada.
    async fn ask(&self, request: Value) -> Result<Value, AppError> {
        self.session.handle(serde_json::from_value(request).unwrap()).await
    }
    async fn get(&self, what: &str) -> Value {
        self.ask(json!({ "type": what })).await.unwrap()
    }
    async fn send(&self, command: Command) -> Result<(), String> {
        self.session.handle(Request::Command { command }).await.map(|_| ()).map_err(|e| e.message)
    }
    async fn fault(&self, fault: Fault) {
        self.session.handle(Request::Simulate { fault }).await.unwrap();
    }
    async fn until(&mut self, check: impl FnMut(&View) -> bool) -> View {
        timeout(Duration::from_secs(300), self.view.wait_for(check))
            .await
            .expect("estado não alcançado")
            .unwrap()
            .clone()
    }
    async fn queue(&mut self) {
        self.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
        self.until(|v| matches!(v.phase, Phase::Lobby(_))).await;
        self.send(Command::StartQueue).await.unwrap();
        self.until(|v| matches!(v.phase, Phase::ReadyCheck(_))).await;
    }
    async fn until_my_pick(&mut self) {
        self.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if s.step == Step::Pick && s.my_turn()))
            .await;
    }
}

fn champion(id: &str) -> String {
    id.into()
}

#[tokio::test(start_paused = true)]
async fn full_cycle_reaches_history_and_returns_home() {
    let mut app = App::new().await;
    app.queue().await;
    app.send(Command::AcceptMatch).await.unwrap();
    app.send(Command::AcceptMatch).await.expect("clique duplo é inofensivo");
    app.until(|v| matches!(v.phase, Phase::ChampionSelect(_))).await;
    assert!(app.send(Command::Pick { champion: champion("Ahri") }).await.is_err(), "ainda é a fase de bans");
    app.send(Command::Ban { champion: champion("Zed") }).await.unwrap();
    app.until_my_pick().await;
    assert!(app.send(Command::Pick { champion: champion("Zed") }).await.is_err(), "banido");
    assert!(app.send(Command::Pick { champion: champion("Inexistente") }).await.is_err());
    app.send(Command::Pick { champion: champion("Teemo") }).await.unwrap();
    let view = app.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if !s.chat.is_empty())).await;
    let Phase::ChampionSelect(select) = view.phase else { unreachable!() };
    assert_eq!((select.bans.len(), select.bans[select.me].as_deref()), (10, Some("Zed")));
    let chat = select.chat;
    app.send(Command::SendMessage { friend: chat.clone(), text: "gl".into() }).await.unwrap();
    app.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if s.step == Step::Final)).await;
    app.send(Command::SetSkin { skin: 1 }).await.unwrap();
    app.until(|v| matches!(v.phase, Phase::Loading(_))).await;
    app.view.changed().await.unwrap();
    let view = app.view.borrow().clone();
    assert!(matches!(view.phase, Phase::PostGame(_)), "sem fase entre o carregamento e o resultado");
    let late = Command::SendMessage { friend: chat, text: "gg".into() };
    assert!(app.send(late).await.is_err(), "o chat da equipe termina com o carregamento");
    let Phase::PostGame(result) = view.phase else { unreachable!() };
    let me = result.players.iter().find(|p| p.player.me).unwrap();
    assert_eq!((me.player.champion.as_str(), me.player.skin), ("Teemo", 1));
    let history = app.get("history").await;
    assert_eq!(history[0]["id"], result.id);
    app.send(Command::ReturnHome).await.unwrap();
    app.until(|v| v.phase == Phase::Home).await;
}

#[tokio::test(start_paused = true)]
async fn timeouts_never_decide_for_the_player() {
    let mut app = App::new().await;
    app.queue().await;
    // Não aceitar: volta ao lobby com explicação.
    app.until(|v| matches!(&v.phase, Phase::Lobby(l) if l.notice.is_some())).await;
    app.queue().await;
    app.send(Command::AcceptMatch).await.unwrap();
    app.until_my_pick().await;
    app.send(Command::Hover { champion: champion("Teemo") }).await.unwrap();
    // Mesmo com um campeão pré-selecionado, o tempo esgotado não confirma a escolha.
    app.until(|v| matches!(&v.phase, Phase::Lobby(l) if l.notice.is_some())).await;
}

#[tokio::test(start_paused = true)]
async fn disconnect_blocks_actions_then_recovers_the_real_state() {
    let mut app = App::new().await;
    app.queue().await;
    app.send(Command::AcceptMatch).await.unwrap();
    app.fault(Fault::Disconnect).await;
    let down = app.until(|v| v.connection == Connection::Reconnecting).await;
    assert!(matches!(down.phase, Phase::ReadyCheck(_)), "mantém a última tela");
    assert!(app.send(Command::DeclineMatch).await.is_err());
    // A partida avançou durante a queda.
    let up = app.until(|v| v.connection == Connection::Connected).await;
    assert!(matches!(up.phase, Phase::ChampionSelect(_)));
}

#[tokio::test(start_paused = true)]
async fn drop_during_loading_shows_the_result_and_saves_it_once() {
    let mut app = App::new().await;
    app.queue().await;
    app.send(Command::AcceptMatch).await.unwrap();
    app.until_my_pick().await;
    app.send(Command::Pick { champion: champion("Teemo") }).await.unwrap();
    app.until(|v| matches!(v.phase, Phase::Loading(_))).await;
    // Carregamento de 6 s; a conexão cai no terceiro segundo e volta no sétimo.
    tokio::time::sleep(Duration::from_secs(3)).await;
    app.fault(Fault::Disconnect).await;
    let down = app.until(|v| v.connection == Connection::Reconnecting).await;
    assert!(matches!(down.phase, Phase::Loading(_)));
    let up = app.until(|v| v.connection == Connection::Connected).await;
    let Phase::PostGame(result) = up.phase else { panic!("a volta mostra o resultado") };
    app.fault(Fault::Disconnect).await;
    app.until(|v| v.connection == Connection::Reconnecting).await;
    app.until(|v| v.connection == Connection::Connected).await;
    let history = app.get("history").await;
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["id"], result.id);
}

#[tokio::test(start_paused = true)]
async fn faulty_streams_keep_the_state_coherent() {
    let mut app = App::new().await;
    // Uma falha por vez: em rajada, um único snapshot já cobriria todas.
    app.fault(Fault::OutOfOrder).await;
    app.until(|v| v.diagnostics.resyncs == 2 && v.diagnostics.stale == 1).await;
    app.fault(Fault::Duplicate).await;
    app.until(|v| v.diagnostics.stale == 2).await;
    app.fault(Fault::UnknownEvent).await;
    let view = app.until(|v| v.diagnostics.unknown == 1).await;
    assert!(view.friends.is_empty());

    app.fault(Fault::ToggleVersion).await;
    app.until(|v| v.connection == Connection::Incompatible).await;
    assert!(app.send(Command::CreateLobby { mode: Mode::Aram }).await.is_err());
    app.fault(Fault::ToggleVersion).await;
    app.until(|v| v.connection == Connection::Connected).await;
    app.send(Command::CreateLobby { mode: Mode::Aram }).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn friends_talk_across_windows_and_restarts() {
    let dir = std::env::temp_dir().join(format!("limiar-amigos-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("limiar.db");
    let open = || World::start(Storage::open(&path).unwrap(), 7, 1);
    let id = |app: &App| app.view.borrow().account.as_ref().unwrap().id.to_string();
    let say = |friend: &str, text: &str| Command::SendMessage { friend: friend.into(), text: text.into() };
    let (ana_id, bia_id);
    {
        let world = open();
        let mut ana = App::enter(&world, "signUp", "Ana").await;
        let mut bia = App::enter(&world, "signUp", "Bia").await;
        (ana_id, bia_id) = (id(&ana), id(&bia));
        for name in ["Ninguem", "ana", "!"] {
            assert!(ana.send(Command::RequestFriend { name: name.into() }).await.is_err(), "{name}");
        }
        assert!(ana.send(say(&bia_id, "oi")).await.is_err(), "só amigos conversam");
        ana.send(Command::RequestFriend { name: " BIA ".into() }).await.unwrap();
        // O pedido aparece sem recarregar e não revela presença.
        let view = bia.until(|v| v.friends.len() == 1).await;
        assert_eq!(
            (view.friends[0].relation, view.friends[0].presence),
            (Relation::Incoming, Presence::Offline)
        );
        bia.send(Command::AnswerFriend { friend: ana_id.clone(), accept: true }).await.unwrap();
        ana.until(|v| v.friends.first().is_some_and(|f| f.presence == Presence::Online)).await;

        // Conversa fechada: conta como não lida. Aberta: chega na hora e já lida.
        assert!(ana.send(say(&bia_id, "   ")).await.is_err());
        assert!(ana.send(say(&bia_id, &"a".repeat(501))).await.is_err());
        ana.send(Command::OpenChat { friend: Some(bia_id.clone()) }).await.unwrap();
        ana.send(say(&bia_id, " oi ")).await.unwrap();
        ana.until(|v| v.messages.last().is_some_and(|m| m.text == "oi" && m.mine)).await;
        bia.until(|v| v.friends[0].unread == 1 && v.messages.is_empty()).await;
        bia.send(Command::OpenChat { friend: Some(ana_id.clone()) }).await.unwrap();
        bia.until(|v| v.friends[0].unread == 0 && v.messages.len() == 1).await;
        ana.send(say(&bia_id, "bora?")).await.unwrap();
        let view = bia.until(|v| v.messages.len() == 2).await;
        assert!(view.friends[0].unread == 0 && !view.messages[1].mine);

        // Presença acompanha a fase e a janela.
        ana.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
        bia.until(|v| v.friends[0].presence == Presence::InParty).await;
        drop(bia);
        ana.until(|v| v.friends[0].presence == Presence::Offline).await;
        ana.send(say(&bia_id, "até mais")).await.unwrap();
    }
    let world = open();
    let mut bia = App::enter(&world, "signIn", "Bia").await;
    assert_eq!(bia.view.borrow().friends[0].unread, 1);
    let mut ana = App::enter(&world, "signIn", "Ana").await;
    ana.send(Command::OpenChat { friend: Some(bia_id) }).await.unwrap();
    ana.until(|v| v.messages.len() == 3).await;
    // Desfazer fecha a conversa e apaga tudo dos dois lados.
    bia.send(Command::RemoveFriend { friend: ana_id }).await.unwrap();
    bia.until(|v| v.friends.is_empty()).await;
    ana.until(|v| v.friends.is_empty() && v.chat.is_none() && v.messages.is_empty()).await;
    drop((ana, bia, world));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test(start_paused = true)]
async fn account_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("limiar-conta-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("limiar.db");
    let open = || World::start(Storage::open(&path).unwrap(), 7, 1);
    let settings = json!({ "motion": "reduced", "fullscreen": false, "socialOpen": true, "matchAlert": false, "backdrop": "Ahri:1" });
    let (wallet, collection);
    let (profile, history) = {
        let mut app = App::enter(&open(), "signUp", "Ana").await;
        app.ask(json!({ "type": "saveSettings", "settings": settings })).await.unwrap();
        app.queue().await;
        app.send(Command::AcceptMatch).await.unwrap();
        app.until_my_pick().await;
        app.send(Command::Pick { champion: champion("Teemo") }).await.unwrap();
        app.until(|v| matches!(v.phase, Phase::PostGame(_))).await;
        let buy = json!({ "type": "buy", "champion": "Teemo", "skin": 0, "currency": "rp" });
        app.ask(json!({ "type": "command", "command": buy })).await.unwrap();
        wallet = app.get("wallet").await;
        collection = app.get("collection").await["champions"].as_array().unwrap().len();
        (app.get("profile").await, app.get("history").await)
    };
    let reward = &history[0]["reward"];
    let start = if reward["levelUp"].is_null() { 1000 } else { 1100 };
    assert_eq!(wallet["ip"], 1500 + reward["ip"].as_u64().unwrap());
    assert!(collection == 21 && wallet["rp"].as_u64().unwrap() < start);
    assert_eq!((&profile["name"], history.as_array().unwrap().len()), (&json!("Ana"), 1));
    let app = App::enter(&open(), "signIn", " ANA ").await;
    assert_eq!(app.get("profile").await, profile);
    assert_eq!(app.get("history").await, history);
    assert_eq!(app.get("wallet").await, wallet);
    assert_eq!(app.get("collection").await["champions"].as_array().unwrap().len(), collection);
    assert_eq!(app.get("settings").await, settings);

    // A senha não está em nenhum arquivo do banco.
    for file in std::fs::read_dir(&dir).unwrap().flatten() {
        let bytes = std::fs::read(file.path()).unwrap();
        assert!(!bytes.windows(PASSWORD.len()).any(|w| w == PASSWORD.as_bytes()), "{:?}", file.path());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test(start_paused = true)]
async fn two_accounts_are_isolated_and_each_has_one_window() {
    let world = world();
    let ana = App::enter(&world, "signUp", "Ana").await;
    let bia = App::enter(&world, "signUp", "Bia").await;
    let mut settings = ana.get("settings").await;
    settings["backdrop"] = json!("Ahri:1");
    ana.ask(json!({ "type": "saveSettings", "settings": settings })).await.unwrap();
    assert_eq!(bia.get("settings").await["backdrop"], "Kindred:0");

    // Fase, loja e conversa de uma não aparecem na outra.
    ana.send(Command::CreateLobby { mode: Mode::Aram }).await.unwrap();
    let buy = json!({ "type": "buy", "champion": "Teemo", "skin": 0, "currency": "rp" });
    ana.ask(json!({ "type": "command", "command": buy })).await.unwrap();
    let has = |c: Value| c["champions"].as_array().unwrap().contains(&json!("Teemo"));
    assert!(has(ana.get("collection").await) && !has(bia.get("collection").await));
    assert_eq!(bia.get("wallet").await["rp"], 1000);
    let view = bia.view.borrow().clone();
    assert!(view.phase == Phase::Home && view.friends.is_empty());

    let sign_in = || json!({ "type": "signIn", "name": "Ana", "password": PASSWORD });
    let other = App::window(&world);
    assert!(other.ask(sign_in()).await.unwrap_err().message.contains("outra janela"));
    assert!(bia.ask(sign_in()).await.unwrap_err().message.contains("já tem uma conta"));
    // Fechar a janela encerra o grupo e libera a conta.
    drop(ana);
    other.ask(sign_in()).await.unwrap();
    assert_eq!(other.view.borrow().phase, Phase::Home);
}

#[tokio::test(start_paused = true)]
async fn signing_out_ends_the_queue_and_clears_the_view() {
    let world = world();
    let mut app = App::enter(&world, "signUp", "Ana").await;
    app.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
    app.send(Command::StartQueue).await.unwrap();
    app.until(|v| matches!(v.phase, Phase::Matchmaking(_))).await;
    app.get("signOut").await;
    let view = app.view.borrow_and_update().clone();
    assert!(view.account.is_none() && view.phase == Phase::Home && view.messages.is_empty());
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert!(!app.view.has_changed().unwrap(), "a fila não continua sem a conta");
    app.ask(json!({ "type": "signIn", "name": "ana", "password": PASSWORD })).await.unwrap();
    let view = app.until(|v| v.connection == Connection::Connected).await;
    assert_eq!((view.phase, view.account.unwrap().name), (Phase::Home, "Ana".into()));
}

#[tokio::test(start_paused = true)]
async fn refused_entries_say_little_and_block_after_five_errors() {
    let world = world();
    let ana = App::enter(&world, "signUp", "Ana").await;
    let app = App::window(&world);
    let try_in = |how: &str, name: &str, password: &str| {
        app.ask(json!({ "type": how, "name": name, "password": password }))
    };
    for name in ["ANA", " ana "] {
        assert!(try_in("signUp", name, PASSWORD).await.unwrap_err().message.contains("em uso"));
    }
    ana.get("signOut").await;

    let secret = "senh4-digitada-errada";
    let wrong = try_in("signIn", "Ana", secret).await.unwrap_err();
    assert_eq!(try_in("signIn", "Ninguem", secret).await.unwrap_err(), wrong);
    assert!(!format!("{wrong:?}").contains(secret));
    for _ in 1..5 {
        assert_eq!(try_in("signIn", "Ana", secret).await.unwrap_err(), wrong);
    }
    let blocked = try_in("signIn", "Ana", PASSWORD).await.unwrap_err();
    assert!(blocked.message.contains("30 segundos"), "a senha certa também espera");
    tokio::time::sleep(Duration::from_secs(30)).await;
    try_in("signIn", "Ana", PASSWORD).await.unwrap();

    let view = serde_json::to_string(&*app.view.borrow()).unwrap();
    assert!(!view.contains(PASSWORD) && !view.contains("argon2"));
    let request = json!({ "type": "signIn", "name": "Ana", "password": PASSWORD });
    let request: Request = serde_json::from_value(request).unwrap();
    assert!(!format!("{request:?}").contains(PASSWORD));
}

#[tokio::test(start_paused = true)]
async fn deleting_the_account_needs_the_password() {
    let app = App::new().await;
    let delete = |password: &str| app.ask(json!({ "type": "deleteAccount", "password": password }));
    assert_eq!(delete("senha-errada").await.unwrap_err().message, "Senha incorreta.");
    assert!(app.view.borrow().account.is_some());
    delete(PASSWORD).await.unwrap();
    assert!(app.view.borrow().account.is_none());
    let back = json!({ "type": "signIn", "name": "Ana", "password": PASSWORD });
    assert!(app.ask(back).await.is_err());
}

#[tokio::test(start_paused = true)]
async fn protected_requests_need_an_account() {
    let app = App::window(&world());
    for open in ["view", "catalog", "settings"] {
        app.get(open).await;
    }
    let settings = app.get("settings").await;
    app.ask(json!({ "type": "saveSettings", "settings": settings })).await.unwrap();
    for request in [
        json!({ "type": "signOut" }),
        json!({ "type": "deleteAccount", "password": PASSWORD }),
        json!({ "type": "profile" }),
        json!({ "type": "collection" }),
        json!({ "type": "clash" }),
        json!({ "type": "news" }),
        json!({ "type": "store" }),
        json!({ "type": "wallet" }),
        json!({ "type": "history" }),
        json!({ "type": "command", "command": { "type": "leaveLobby" } }),
        json!({ "type": "simulate", "fault": "disconnect" }),
    ] {
        assert_eq!(app.ask(request.clone()).await.unwrap_err().code, "unauthenticated", "{request}");
    }
}
