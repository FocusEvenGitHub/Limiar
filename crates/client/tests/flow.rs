use limiar_client::{
    champion_select::{ChampionSelect, Step},
    core::{AppError, Command, Connection, Fault, Honor, HonorKind, MatchResult, Phase},
    gameflow::View,
    matchmaking::{Level, Lobby, LobbySeat, Mode, ReadyCheck, Role},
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
    fn id(&self) -> String {
        self.view.borrow().account.as_ref().unwrap().id.to_string()
    }
    async fn befriend(&mut self, other: &mut App) {
        let name = other.view.borrow().account.as_ref().unwrap().name.clone();
        self.send(Command::RequestFriend { name }).await.unwrap();
        other.send(Command::AnswerFriend { friend: self.id(), accept: true }).await.unwrap();
        self.until(|v| v.friends.iter().any(|f| f.presence == Presence::Online)).await;
    }
    /// Convida e entra no grupo.
    async fn join(&mut self, other: &mut App) {
        self.send(Command::Invite { friend: other.id() }).await.unwrap();
        let party = other.until(|v| !v.invites.is_empty()).await.invites[0].party.clone();
        other.send(Command::AnswerInvite { party, accept: true }).await.unwrap();
        self.until(|v| matches!(&v.phase, Phase::Lobby(l) if l.members.len() == 2)).await;
    }
    async fn ready(&mut self) -> ReadyCheck {
        let view = self.until(|v| matches!(v.phase, Phase::ReadyCheck(_))).await;
        let Phase::ReadyCheck(check) = view.phase else { unreachable!() };
        check
    }
    async fn lobby(&mut self, check: impl Fn(&Lobby) -> bool) -> Lobby {
        let view = self.until(|v| matches!(&v.phase, Phase::Lobby(l) if check(l))).await;
        let Phase::Lobby(lobby) = view.phase else { unreachable!() };
        lobby
    }
    async fn select(&mut self, check: impl Fn(&ChampionSelect) -> bool) -> ChampionSelect {
        let view = self.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if check(s))).await;
        let Phase::ChampionSelect(select) = view.phase else { unreachable!() };
        select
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
    for missing in ["Inexistente", "Teemo"] {
        let error = app.send(Command::Pick { champion: champion(missing) }).await.unwrap_err();
        assert!(error.contains("não tem este campeão"), "{missing}: {error}");
    }
    app.send(Command::Pick { champion: champion("Ahri") }).await.unwrap();
    let view = app.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if !s.chat.is_empty())).await;
    let Phase::ChampionSelect(select) = view.phase else { unreachable!() };
    assert_eq!((select.bans.len(), select.bans[select.me].as_deref()), (10, Some("Zed")));
    let chat = select.chat;
    app.send(Command::SendMessage { friend: chat.clone(), text: "gl".into() }).await.unwrap();
    app.until(|v| matches!(&v.phase, Phase::ChampionSelect(s) if s.step == Step::Final)).await;
    assert!(app.send(Command::SetSkin { skin: 1 }).await.is_err(), "visual que a conta não tem");
    app.ask(json!({ "type": "command", "command": { "type": "buy", "champion": "Ahri", "skin": 1, "currency": "rp" } })).await.unwrap();
    app.send(Command::SetSkin { skin: 1 }).await.unwrap();
    let spells = ["SummonerFlash", "SummonerHeal"].map(String::from);
    app.send(Command::SetSpells { spells: spells.clone() }).await.unwrap();
    app.until(|v| matches!(v.phase, Phase::Loading(_))).await;
    app.view.changed().await.unwrap();
    let view = app.view.borrow().clone();
    assert!(matches!(view.phase, Phase::PostGame(_)), "sem fase entre o carregamento e o resultado");
    let late = Command::SendMessage { friend: chat, text: "gg".into() };
    assert!(app.send(late).await.is_err(), "o chat da equipe termina com o carregamento");
    let Phase::PostGame(result) = view.phase else { unreachable!() };
    let me = result.players.iter().find(|p| p.player.me).unwrap();
    assert_eq!((me.player.champion.as_str(), me.player.skin), ("Ahri", 1));
    assert_eq!((&me.player.spells[..], me.player.rune_page.as_str()), (&spells[..], "Conquistador"));
    assert!(result.players.iter().filter(|p| !p.player.me).all(|p| p.player.name.starts_with("Simulado ")));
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
    app.send(Command::Pick { champion: champion("Ahri") }).await.unwrap();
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
        app.send(Command::Pick { champion: champion("Ahri") }).await.unwrap();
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
    assert_eq!(bia.get("settings").await["backdrop"], "");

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

#[tokio::test(start_paused = true)]
async fn a_party_needs_consent_and_obeys_its_leader() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    let reserved = json!({ "type": "signUp", "name": "simulado 3", "password": PASSWORD });
    assert!(App::window(&world).ask(reserved).await.is_err());
    ana.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
    assert!(ana.send(Command::Invite { friend: bia.id() }).await.is_err(), "só amigos");
    ana.send(Command::LeaveLobby).await.unwrap();
    ana.befriend(&mut bia).await;
    ana.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();

    // Recusar, deixar vencer e aceitar depois do prazo não colocam ninguém no grupo.
    ana.send(Command::Invite { friend: bia.id() }).await.unwrap();
    let party = bia.until(|v| !v.invites.is_empty()).await.invites[0].party.clone();
    ana.lobby(|l| l.invited == [bia.id()]).await;
    bia.send(Command::AnswerInvite { party: party.clone(), accept: false }).await.unwrap();
    ana.lobby(|l| l.invited.is_empty()).await;
    ana.send(Command::Invite { friend: bia.id() }).await.unwrap();
    bia.until(|v| !v.invites.is_empty()).await;
    tokio::time::sleep(Duration::from_secs(31)).await;
    bia.until(|v| v.invites.is_empty()).await;
    assert!(bia.send(Command::AnswerInvite { party, accept: true }).await.is_err());
    assert_eq!(bia.view.borrow().phase, Phase::Home);

    ana.join(&mut bia).await;
    bia.send(Command::SetRoles { roles: [Role::Support, Role::Top] }).await.unwrap();
    ana.lobby(|l| l.members[1].roles[0] == Role::Support && l.members[0].leader).await;
    for command in [
        Command::StartQueue,
        Command::CreateLobby { mode: Mode::Aram },
        Command::Kick { member: ana.id() },
        Command::Invite { friend: ana.id() },
    ] {
        assert!(bia.send(command).await.is_err());
    }
    ana.send(Command::CreateLobby { mode: Mode::RankedSolo }).await.unwrap();
    bia.lobby(|l| l.mode == Mode::RankedSolo && l.members.len() == 2).await;
    // Na fila, sair tira o grupo inteiro; a liderança passa adiante.
    ana.send(Command::StartQueue).await.unwrap();
    bia.until(|v| matches!(v.phase, Phase::Matchmaking(_))).await;
    assert!(bia.send(Command::CancelQueue).await.is_err());
    drop(ana);
    let lobby = bia.lobby(|l| l.members.len() == 1).await;
    assert!(lobby.members[0].leader && lobby.notice.unwrap().starts_with("Ana saiu"));
    bia.send(Command::StartQueue).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn groups_meet_in_the_same_match_only_in_the_same_mode() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    let mut caio = App::enter(&world, "signUp", "Caio").await;
    let start = tokio::time::Instant::now();
    for (app, mode) in [(&ana, Mode::Draft), (&bia, Mode::Draft), (&caio, Mode::Aram)] {
        app.send(Command::CreateLobby { mode }).await.unwrap();
        app.send(Command::StartQueue).await.unwrap();
    }
    assert_eq!((ana.ready().await.ready, bia.ready().await.ready, caio.ready().await.ready), (8, 8, 9));
    assert!(start.elapsed() <= Duration::from_secs(9));
    ana.send(Command::AcceptMatch).await.unwrap();
    bia.until(|v| matches!(&v.phase, Phase::ReadyCheck(r) if r.ready == 9 && !r.accepted)).await;
    // Bia recusa: volta ao lobby. Ana continua na fila, com o tempo que já tinha, e encontra outra partida.
    bia.send(Command::DeclineMatch).await.unwrap();
    bia.lobby(|_| true).await;
    let view = ana.until(|v| matches!(v.phase, Phase::Matchmaking(_))).await;
    let Phase::Matchmaking(queue) = view.phase else { unreachable!() };
    assert!(queue.notice.is_some());
    assert_eq!(ana.ready().await.ready, 9);
}

#[tokio::test(start_paused = true)]
async fn opponents_share_the_draft_without_seeing_secrets() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    for app in [&mut ana, &mut bia] {
        app.send(Command::CreateLobby { mode: Mode::RankedFlex }).await.unwrap();
        app.send(Command::StartQueue).await.unwrap();
    }
    for app in [&mut ana, &mut bia] {
        app.ready().await;
        app.send(Command::AcceptMatch).await.unwrap();
    }
    let (a, b) = (ana.select(|_| true).await, bia.select(|_| true).await);
    assert_eq!((a.slots[a.me].name.as_str(), b.slots[b.me].name.as_str()), ("Ana", "Bia"));
    assert!(a.me < 5 && b.me < 5 && a.slots[5 + b.me].name == "Bia" && a.chat != b.chat);
    ana.send(Command::Hover { champion: champion("Zed") }).await.unwrap();
    ana.select(|s| s.slots[s.me].hover.as_deref() == Some("Zed")).await;
    let bia_sees = |bia: &App| serde_json::to_string(&bia.view.borrow().phase).unwrap();
    assert!(!bia_sees(&bia).contains("Zed"));
    ana.send(Command::Ban { champion: champion("Zed") }).await.unwrap();
    // O banimento oculto não vaza nem por erro: a outra conta pode banir o mesmo.
    assert!(!bia_sees(&bia).contains("Zed"));
    bia.send(Command::Ban { champion: champion("Zed") }).await.unwrap();
    let a = ana.select(|s| s.step == Step::Pick).await;
    assert_eq!(a.bans.iter().flatten().filter(|id| *id == "Zed").count(), 2);
    let secret = Command::SendMessage { friend: a.chat, text: "plano secreto".into() };
    ana.send(secret).await.unwrap();
    ana.until(|v| v.messages.iter().any(|m| m.sender.as_deref() == Some("Ana"))).await;

    // Quem escolhe primeiro fica com o campeão.
    ana.until_my_pick().await;
    let free = |s: &ChampionSelect, id: &str| !s.bans.iter().flatten().any(|b| b == id);
    let pick =
        ["Ahri", "Orianna", "Syndra", "Garen"].into_iter().find(|id| free(&ana_select(&ana), id)).unwrap();
    ana.send(Command::Pick { champion: champion(pick) }).await.unwrap();
    bia.until_my_pick().await;
    assert!(bia.view.borrow().messages.is_empty());
    assert!(bia.send(Command::Pick { champion: champion(pick) }).await.is_err());

    // Queda e volta mostram a mesma partida. Sem escolher, ela é cancelada para todos.
    ana.fault(Fault::Disconnect).await;
    ana.until(|v| v.connection == Connection::Reconnecting).await;
    ana.until(|v| v.connection == Connection::Connected).await;
    let again = ana_select(&ana);
    assert_eq!(again.slots[again.me].champion.as_deref(), Some(pick));
    bia.lobby(|l| l.notice.is_some()).await;
    ana.until(|v| matches!(v.phase, Phase::Matchmaking(_) | Phase::ReadyCheck(_))).await;
    for app in [&ana, &bia] {
        assert_eq!(app.get("history").await, json!([]));
        assert_eq!(app.get("wallet").await["ip"], 1500);
    }
}

fn ana_select(app: &App) -> ChampionSelect {
    let Phase::ChampionSelect(select) = app.view.borrow().phase.clone() else { panic!("fora da seleção") };
    select
}

#[tokio::test(start_paused = true)]
async fn a_party_plays_together_and_a_closed_window_still_gets_the_result() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    let mut caio = App::enter(&world, "signUp", "Caio").await;
    ana.befriend(&mut bia).await;
    ana.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
    caio.send(Command::CreateLobby { mode: Mode::Draft }).await.unwrap();
    ana.join(&mut bia).await;
    ana.send(Command::StartQueue).await.unwrap();
    caio.send(Command::StartQueue).await.unwrap();
    for app in [&mut ana, &mut bia, &mut caio] {
        app.ready().await;
        app.send(Command::AcceptMatch).await.unwrap();
    }
    let chat = ana.select(|_| true).await.chat;
    ana.send(Command::SendMessage { friend: chat, text: "oi, time".into() }).await.unwrap();
    bia.until(|v| v.messages.iter().any(|m| !m.mine && m.sender.as_deref() == Some("Ana"))).await;
    let mut waiting = vec![&mut ana, &mut bia, &mut caio];
    while !waiting.is_empty() {
        for app in &mut waiting {
            let select = app.select(|_| true).await;
            if select.step == Step::Pick && select.my_turn() {
                let taken = |id: &&str| {
                    select
                        .bans
                        .iter()
                        .flatten()
                        .chain(select.slots.iter().filter_map(|s| s.champion.as_ref()))
                        .any(|t| t == id)
                };
                let id = limiar_client::store::starters().find(|id| !taken(id)).unwrap();
                app.send(Command::Pick { champion: champion(id) }).await.unwrap();
                app.select(|s| s.slots[s.me].champion.is_some()).await;
            }
        }
        waiting.retain(|app| {
            let select = ana_select(app);
            select.slots[select.me].champion.is_none()
        });
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    for app in [&mut ana, &mut bia, &mut caio] {
        app.until(|v| matches!(v.phase, Phase::Loading(_))).await;
    }
    // Bia fecha no carregamento: a partida segue e entra no histórico dela.
    drop(bia);
    let result = |v: View| match v.phase {
        Phase::PostGame(result) => result,
        _ => unreachable!(),
    };
    let a = result(ana.until(|v| matches!(v.phase, Phase::PostGame(_))).await);
    let c = result(caio.until(|v| matches!(v.phase, Phase::PostGame(_))).await);
    let mut bia = App::enter(&world, "signIn", "Bia").await;
    let b = bia.get("history").await;
    assert_eq!((b[0]["id"].as_str(), &a.id), (Some(c.id.as_str()), &c.id));
    assert!(b[0]["win"] == a.win && a.win != c.win);
    // O mesmo placar, visto do outro lado.
    let line = |r: &limiar_client::core::MatchResult, i: usize| {
        (r.players[i].player.name.clone(), r.players[i].kills, r.players[i].damage)
    };
    assert!((0..10).all(|i| line(&a, i) == line(&c, (i + 5) % 10)));
    assert!(bia.get("wallet").await["ip"].as_u64().unwrap() > 1500);

    // De volta ao grupo: quem lidera espera os outros saírem do resultado.
    assert_eq!(bia.until(|_| true).await.phase, Phase::Home);
    ana.send(Command::PlayAgain).await.unwrap();
    ana.join(&mut bia).await;
    ana.send(Command::StartQueue).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn ten_accounts_start_at_once_without_simulated_players() {
    let world = world();
    let mut apps = vec![];
    for n in 0..10 {
        apps.push(App::enter(&world, "signUp", &format!("Conta {n}")).await);
    }
    let start = tokio::time::Instant::now();
    for app in &apps {
        app.send(Command::CreateLobby { mode: Mode::Aram }).await.unwrap();
        app.send(Command::StartQueue).await.unwrap();
    }
    for app in &mut apps {
        assert_eq!(app.ready().await.ready, 0);
        assert_eq!(app.view.borrow().diagnostics.resyncs, 1, "só o snapshot da entrada");
    }
    assert!(start.elapsed() < Duration::from_secs(1));
    for app in &apps {
        app.send(Command::AcceptMatch).await.unwrap();
    }
    for app in &mut apps {
        let select = app.select(|_| true).await;
        assert!(select.slots.iter().all(|s| s.name.starts_with("Conta ")));
    }
}

/// Escolhe na própria vez e espera o resultado.
async fn finish(app: &mut App, pick: &str) -> MatchResult {
    app.until_my_pick().await;
    app.send(Command::Pick { champion: champion(pick) }).await.unwrap();
    let view = app.until(|v| matches!(v.phase, Phase::PostGame(_))).await;
    let Phase::PostGame(result) = view.phase else { unreachable!() };
    result
}

#[tokio::test(start_paused = true)]
async fn practice_starts_at_once_with_any_champion_and_pays_nothing() {
    let mut app = App::new().await;
    let wallet = app.get("wallet").await;
    app.send(Command::CreateLobby { mode: Mode::Practice }).await.unwrap();
    app.send(Command::SetLevel { level: Level::Hard }).await.unwrap();
    assert!(app.send(Command::SetBans { on: true }).await.is_err(), "só na personalizada");
    let lobby = app.lobby(|l| l.level == Some(Level::Hard)).await;
    assert_eq!((lobby.limit, lobby.seats.len()), (1, 0));
    app.send(Command::StartQueue).await.unwrap();
    let select = app.select(|_| true).await;
    assert_eq!((select.step, select.banning, select.free), (Step::Pick, false, true));
    let seated: Vec<_> = (0..10).filter(|i| !select.slots[*i].empty).collect();
    assert_eq!(seated, [2, 7], "só quem joga e o adversário da mesma função");
    let result = finish(&mut app, "Teemo").await;
    assert_eq!((result.mode.as_str(), result.players.len()), ("Treino", 2));
    let reward = result.reward.unwrap();
    assert_eq!((reward.ip, reward.xp, reward.rp, reward.level_up), (0, 0, 0, None));
    assert_eq!(app.get("wallet").await, wallet);
    assert_eq!(app.get("history").await, json!([]));
    assert_eq!(app.get("profile").await["xpInLevel"], 0);
    app.send(Command::PlayAgain).await.unwrap();
    assert_eq!(app.lobby(|_| true).await.level, Some(Level::Hard), "o grupo guarda o nível");
}

#[tokio::test(start_paused = true)]
async fn bots_pay_half_and_do_not_rank() {
    let mut app = App::new().await;
    app.send(Command::CreateLobby { mode: Mode::Bots }).await.unwrap();
    app.send(Command::StartQueue).await.unwrap();
    let select = app.select(|_| true).await;
    assert!(select.slots.iter().all(|s| !s.empty) && !select.free);
    app.until_my_pick().await;
    let error = app.send(Command::Pick { champion: champion("Teemo") }).await.unwrap_err();
    assert!(error.contains("não tem este campeão"));
    let result = finish(&mut app, "Ahri").await;
    let reward = result.reward.unwrap();
    assert_eq!((reward.ip, reward.xp), if result.win { (125, 100) } else { (75, 60) });
    assert_eq!(result.ranking, None);
    assert_eq!(app.get("history").await[0]["mode"], "Contra simulados");
    assert_eq!(app.get("wallet").await["ip"], 1500 + reward.ip);
}

#[tokio::test(start_paused = true)]
async fn custom_match_puts_accounts_on_opposite_teams() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    ana.befriend(&mut bia).await;
    ana.send(Command::CreateLobby { mode: Mode::Custom }).await.unwrap();
    let error = ana.send(Command::StartQueue).await.unwrap_err();
    assert!(error.contains("Cada time precisa"), "{error}");
    ana.join(&mut bia).await;
    let person = |id| LobbySeat::Person { id };
    let lobby = ana.lobby(|l| l.members.len() == 2).await;
    assert_eq!((&lobby.seats[0], &lobby.seats[5]), (&person(ana.id()), &person(bia.id())), "um em cada time");
    let bot = Command::SetBot { seat: 9, level: Some(Level::Easy) };
    assert!(bia.send(bot.clone()).await.unwrap_err().contains("Só quem lidera"));
    assert!(bia.send(Command::SetBans { on: false }).await.is_err());
    ana.send(bot).await.unwrap();
    for seat in [0, 9, 10] {
        assert!(bia.send(Command::TakeSeat { seat }).await.is_err(), "lugar {seat} ocupado ou inexistente");
    }
    bia.send(Command::TakeSeat { seat: 7 }).await.unwrap();
    let taken = Command::SetBot { seat: 7, level: Some(Level::Hard) };
    assert!(ana.send(taken).await.unwrap_err().contains("ocupado"));
    let lobby = ana.lobby(|l| l.seats[7] == person(bia.id())).await;
    assert_eq!(
        (&lobby.seats[5], &lobby.seats[9]),
        (&LobbySeat::Empty, &LobbySeat::Bot { level: Level::Easy })
    );
    ana.send(Command::StartQueue).await.unwrap();
    // Com banimentos; só os lugares ocupados banem.
    assert_eq!(ana.select(|_| true).await.step, Step::Ban);
    let select = ana.select(|s| s.step == Step::Pick).await;
    assert_eq!(select.bans.iter().flatten().count(), 1, "só o simulado baniu");
    ana.until_my_pick().await;
    ana.send(Command::Pick { champion: champion("Ahri") }).await.unwrap();
    let theirs = finish(&mut bia, "Jinx").await;
    let Phase::PostGame(mine) = ana.until(|v| matches!(v.phase, Phase::PostGame(_))).await.phase else {
        unreachable!()
    };
    assert_ne!(mine.win, theirs.win);
    assert_eq!((mine.players.len(), theirs.players.iter().filter(|p| p.player.ally).count()), (3, 2));
    assert_eq!(mine.reward.unwrap().ip, 0);
    assert_eq!(bia.get("history").await.as_array().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn leaving_a_custom_select_returns_the_group_to_the_lobby() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    ana.befriend(&mut bia).await;
    ana.send(Command::CreateLobby { mode: Mode::Custom }).await.unwrap();
    ana.join(&mut bia).await;
    ana.send(Command::SetBans { on: false }).await.unwrap();
    ana.send(Command::StartQueue).await.unwrap();
    assert_eq!(bia.select(|_| true).await.step, Step::Pick);
    drop(bia);
    let lobby = ana.lobby(|l| l.notice.is_some()).await;
    assert_eq!((lobby.members.len(), &lobby.seats[5]), (1, &LobbySeat::Empty));
}

#[tokio::test(start_paused = true)]
async fn honor_is_given_once_and_shows_on_the_profile() {
    let world = world();
    let mut ana = App::enter(&world, "signUp", "Ana").await;
    let mut bia = App::enter(&world, "signUp", "Bia").await;
    let honor = |player| Command::Honor { honor: Honor { player, kind: HonorKind::Teamwork } };
    assert!(ana.send(honor(1)).await.is_err(), "fora do resultado");
    ana.befriend(&mut bia).await;
    ana.send(Command::CreateLobby { mode: Mode::Custom }).await.unwrap();
    ana.join(&mut bia).await;
    bia.send(Command::TakeSeat { seat: 1 }).await.unwrap();
    for (seat, level) in [(2, Level::Easy), (5, Level::Easy)] {
        ana.send(Command::SetBot { seat, level: Some(level) }).await.unwrap();
    }
    ana.send(Command::SetBans { on: false }).await.unwrap();
    ana.send(Command::StartQueue).await.unwrap();
    ana.until_my_pick().await;
    ana.send(Command::Pick { champion: champion("Ahri") }).await.unwrap();
    let theirs = finish(&mut bia, "Jinx").await;
    let mine = ana.until(|v| matches!(v.phase, Phase::PostGame(_))).await;
    let Phase::PostGame(result) = mine.phase else { unreachable!() };
    let at = |name: &str| result.players.iter().position(|p| p.player.name.starts_with(name)).unwrap();
    let foe = result.players.iter().position(|p| !p.player.ally).unwrap();
    let before = (ana.get("wallet").await, bia.get("wallet").await);
    for wrong in [at("Ana"), foe, 99] {
        assert!(ana.send(honor(wrong)).await.is_err(), "posição {wrong}");
    }
    ana.send(honor(at("Bia"))).await.unwrap();
    ana.send(honor(at("Simulado 3"))).await.expect("a segunda não troca nem soma");
    let given = Some(Honor { player: at("Bia"), kind: HonorKind::Teamwork });
    ana.until(|v| matches!(&v.phase, Phase::PostGame(r) if r.honor == given)).await;
    assert_eq!(ana.get("history").await[0]["honor"]["player"], at("Bia"));
    // Bia reconhece um simulado: fica só no resultado dela.
    let bot = theirs.players.iter().position(|p| p.player.name.starts_with("Simulado 3")).unwrap();
    bia.send(honor(bot)).await.unwrap();
    assert_eq!(bia.get("profile").await["honors"], json!({ "calm": 0, "teamwork": 1, "leadership": 0 }));
    assert_eq!(ana.get("profile").await["honors"], json!({ "calm": 0, "teamwork": 0, "leadership": 0 }));
    assert_eq!((ana.get("wallet").await, bia.get("wallet").await), before);
}

#[tokio::test(start_paused = true)]
async fn practice_and_solo_teams_have_no_one_to_honor() {
    let mut app = App::new().await;
    app.send(Command::CreateLobby { mode: Mode::Practice }).await.unwrap();
    app.send(Command::StartQueue).await.unwrap();
    finish(&mut app, "Teemo").await;
    for player in 0..2 {
        let honor = Honor { player, kind: HonorKind::Calm };
        assert!(app.send(Command::Honor { honor }).await.is_err());
    }
}
