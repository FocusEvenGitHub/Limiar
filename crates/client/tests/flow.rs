use limiar_client::{
    champion_select::Step,
    core::{Connection, Phase},
    gameflow::View,
    integration::{Command, Fault, mock::MockProvider},
    matchmaking::Mode,
    session::{Request, Session},
    storage::Storage,
};
use std::{sync::Arc, time::Duration};
use tokio::{sync::watch, time::timeout};

struct App {
    session: Session,
    view: watch::Receiver<View>,
}

impl App {
    async fn new() -> Self {
        let session = Session::start(Arc::new(MockProvider::new(7, 1)), Storage::in_memory().unwrap());
        let view = session.subscribe();
        let mut app = Self { session, view };
        app.until(|v| v.connection == Connection::Connected).await;
        app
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
    let history = app.session.handle(Request::History).await.unwrap();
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
    let history = app.session.handle(Request::History).await.unwrap();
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
    assert_eq!(view.friends.len(), 6);

    app.fault(Fault::ToggleVersion).await;
    app.until(|v| v.connection == Connection::Incompatible).await;
    assert!(app.send(Command::CreateLobby { mode: Mode::Aram }).await.is_err());
    app.fault(Fault::ToggleVersion).await;
    app.until(|v| v.connection == Connection::Connected).await;
    app.send(Command::CreateLobby { mode: Mode::Aram }).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn chat_and_party_validate_input() {
    let mut app = App::new().await;
    let say = |text: String| Command::SendMessage { friend: "f1".into(), text };
    assert!(app.send(say("   ".into())).await.is_err());
    assert!(app.send(say("a".repeat(501))).await.is_err());
    app.send(say(" oi ".into())).await.unwrap();
    app.until(|v| v.messages.last().is_some_and(|m| m.text == "oi" && m.mine)).await;

    app.send(Command::CreateLobby { mode: Mode::RankedSolo }).await.unwrap();
    app.send(Command::Invite { friend: "f1".into() }).await.unwrap();
    assert!(app.send(Command::Invite { friend: "f1".into() }).await.is_err(), "repetido");
    assert!(app.send(Command::Invite { friend: "f2".into() }).await.is_err(), "grupo cheio");
    assert!(app.send(Command::Invite { friend: "f6".into() }).await.is_err(), "offline");
}
