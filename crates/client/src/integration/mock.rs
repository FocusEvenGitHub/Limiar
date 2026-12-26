//! Simulação completa, sem rede. Só os outros participantes agem sozinhos; o jogador nunca.
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};
use tokio::{
    sync::{Notify, mpsc},
    time::{Instant, sleep_until},
};

use super::{Capability, ClientProvider, Command, Fault, Status};
use crate::{
    champion_select::{ChampionSelect, PICK_ORDER, RUNE_PAGES, Slot, Step},
    collection::{Collection, Loot, News, Profile, Ranking, Tournament, catalog},
    core::{
        AppError, BoxFuture, Envelope, Event, Match, MatchResult, PROTOCOL, Phase, Player, PlayerResult,
        Result, Signal, Snapshot, now_ms,
    },
    matchmaking::{Lobby, Member, Mode, Queue, ReadyCheck, Role},
    social::{Friend, Message, Presence, push_message, validate_message},
    store::Store,
};

const ME: &str = "Visitante";
const MY_CELL: usize = 2;
const ROLES: [Role; 5] = [Role::Top, Role::Jungle, Role::Mid, Role::Bottom, Role::Support];
const RECONNECT: Duration = Duration::from_secs(4);
const READY_SECS: u64 = 12;
const BAN_SECS: u64 = 30;
const PICK_SECS: u64 = 30;
const FINAL_SECS: u64 = 15;
const MATCH_SECS: u64 = 90;

/// Sugestões usadas pelos participantes simulados, por função.
const POOL: [&[&str]; 5] = [
    &["Aatrox", "Camille", "Garen", "Ornn", "Fiora", "Shen"],
    &["LeeSin", "Viego", "Sejuani", "Vi", "Elise", "Lillia"],
    &["Ahri", "Orianna", "Syndra", "Viktor", "Zed", "Vex"],
    &["Jinx", "Kaisa", "Ezreal", "Jhin", "Ashe", "Xayah"],
    &["Thresh", "Nami", "Lulu", "Rakan", "Leona", "Milio"],
];

struct Sim {
    tx: Option<mpsc::Sender<Signal>>,
    connected: bool,
    protocol: u32,
    epoch: u64,
    seq: u64,
    phase: Phase,
    lobby: Option<Lobby>,
    friends: Vec<Friend>,
    messages: Vec<Message>,
    next_message: u64,
    store: Store,
    deadline: Option<Instant>,
    reconnect_at: Option<Instant>,
    speed: u32,
    rng: u64,
}

pub struct MockProvider {
    sim: Arc<Mutex<Sim>>,
    changed: Arc<Notify>,
}

impl MockProvider {
    /// `speed` acelera apenas as esperas que não dependem do jogador.
    pub fn new(seed: u64, speed: u32) -> Self {
        let friend = |id: &str, name: &str, presence| Friend { id: id.into(), name: name.into(), presence };
        let sim = Sim {
            tx: None,
            connected: true,
            protocol: PROTOCOL,
            epoch: 1,
            seq: 0,
            phase: Phase::Home,
            lobby: None,
            friends: vec![
                friend("f1", "Marola", Presence::Online),
                friend("f2", "Dona Neblina", Presence::Online),
                friend("f3", "Quartzo", Presence::InGame),
                friend("f4", "Pé de Vento", Presence::Away),
                friend("f5", "Tamborim", Presence::Online),
                friend("f6", "Farol Velho", Presence::Offline),
            ],
            messages: vec![Message {
                id: 1,
                friend_id: "f1".into(),
                mine: false,
                text: "Bora uma hoje?".into(),
                sent_at: now_ms(),
            }],
            next_message: 2,
            store: Store::default(),
            deadline: None,
            reconnect_at: None,
            speed: speed.max(1),
            rng: seed | 1,
        };
        Self { sim: Arc::new(Mutex::new(sim)), changed: Arc::new(Notify::new()) }
    }

    fn sim(&self) -> MutexGuard<'_, Sim> {
        self.sim.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl ClientProvider for MockProvider {
    fn connect(&self) -> mpsc::Receiver<Signal> {
        let (tx, rx) = mpsc::channel(256);
        let _ = tx.try_send(Signal::Connected);
        self.sim().tx = Some(tx);
        let (sim, changed) = (self.sim.clone(), self.changed.clone());
        // Dorme até o próximo prazo ou até um comando: não há polling.
        tokio::spawn(async move {
            loop {
                let next = {
                    let s = sim.lock().unwrap_or_else(|e| e.into_inner());
                    [s.deadline, s.reconnect_at].into_iter().flatten().min()
                };
                tokio::select! {
                    () = sleep_until(next.unwrap_or_else(Instant::now)), if next.is_some() => {
                        sim.lock().unwrap_or_else(|e| e.into_inner()).wake(Instant::now());
                    }
                    () = changed.notified() => {}
                }
            }
        });
        rx
    }

    fn snapshot(&self) -> BoxFuture<'_, Result<Snapshot>> {
        Box::pin(async {
            let s = self.sim();
            if !s.connected {
                return Err(AppError::unavailable("Cliente desconectado."));
            }
            Ok(Snapshot {
                protocol: s.protocol,
                epoch: s.epoch,
                seq: s.seq,
                phase: s.phase.clone(),
                friends: s.friends.clone(),
                messages: s.messages.clone(),
            })
        })
    }

    fn execute(&self, command: Command) -> BoxFuture<'_, Result<()>> {
        Box::pin(async {
            let result = self.sim().execute(command);
            self.changed.notify_one();
            result
        })
    }

    fn profile(&self) -> BoxFuture<'_, Result<Profile>> {
        let rank = |queue: &str, tier: &str, points, wins, losses| Ranking {
            queue: queue.into(),
            tier: tier.into(),
            points,
            wins,
            losses,
        };
        Box::pin(async move {
            Ok(Profile {
                name: ME.into(),
                tag: "DEMO".into(),
                level: 148,
                progress: 62,
                queues: vec![
                    rank(Mode::RankedSolo.label(), "Ouro II", 64, 71, 63),
                    rank(Mode::RankedFlex.label(), "Platina IV", 12, 28, 21),
                ],
            })
        })
    }

    fn collection(&self) -> BoxFuture<'_, Result<Collection>> {
        let loot = |name: &str, kind: &str, count| Loot { name: name.into(), kind: kind.into(), count };
        Box::pin(async move {
            let store = &self.sim().store;
            Ok(Collection {
                champions: store.champions(),
                skins: store.skins(),
                loot: vec![
                    loot("Baú de demonstração", "Baú", 2),
                    loot("Chave de demonstração", "Chave", 3),
                    loot("Fragmento de campeão", "Fragmento", 7),
                    loot("Fragmento de visual", "Fragmento", 4),
                ],
            })
        })
    }

    fn clash(&self) -> BoxFuture<'_, Result<Vec<Tournament>>> {
        const DAY: u64 = 86_400_000;
        let cup = |day: &str, days| Tournament {
            name: "Copa de demonstração".into(),
            day: day.into(),
            starts_at: now_ms() + days * DAY,
        };
        Box::pin(async move { Ok(vec![cup("Dia 1", 9), cup("Dia 2", 10)]) })
    }

    fn news(&self) -> BoxFuture<'_, Result<Vec<News>>> {
        let item = |kind: &str, title: &str, text: &str, page: Option<&str>| News {
            kind: kind.into(),
            title: title.into(),
            text: text.into(),
            page: page.map(Into::into),
        };
        Box::pin(async move {
            Ok(vec![
                item(
                    "Temporada",
                    "A temporada de demonstração começou",
                    "Jogue uma partida simulada do lobby ao resultado. Nada aqui altera a sua conta.",
                    None,
                ),
                item(
                    "Clash",
                    "Copa de demonstração em dois dias de disputa",
                    "Veja as datas fictícias e o que o Limiar pode, ou não, fazer no Clash.",
                    Some("clash"),
                ),
                item(
                    "Coleção",
                    "Escolha a arte de fundo da sua Home",
                    "Abra um campeão na mochila e clique em qualquer visual para usá-lo aqui.",
                    Some("collection"),
                ),
            ])
        })
    }

    fn store(&self) -> BoxFuture<'_, Result<Store>> {
        Box::pin(async { Ok(self.sim().store.clone()) })
    }

    fn capabilities(&self) -> Vec<Capability> {
        use Status::*;
        let cap = |name, status, note| Capability { name, status, note };
        vec![
            cap("Conexão com o cliente oficial", Simulated, "Nenhum contato com o cliente da Riot."),
            cap("Lobby, fila e aceite manual", Simulated, "Depende de autorização da Riot."),
            cap("Seleção, bans, runas e feitiços", Simulated, "Depende de autorização da Riot."),
            cap("Amigos e chat", Simulated, "Mensagens ficam só na memória."),
            cap("Perfil e ranking", Simulated, "Há API oficial; exige chave e registro."),
            cap("Coleção e espólios", ReadOnlyDemo, "Catálogo real, posse simulada. Sem abrir ou forjar."),
            cap("Novidades da Home", Simulated, "Conteúdo fictício. Nenhuma fonte oficial validada."),
            cap("Clash", ReadOnlyDemo, "Sem inscrição nem formação de equipe."),
            cap("Aceite, ban e escolha automáticos", Unsupported, "Não serão implementados."),
            cap("Loja", Simulated, "Saldos e preços fictícios. Compra real, só no cliente da Riot."),
        ]
    }

    fn simulate(&self, fault: Fault) -> Result<()> {
        self.sim().simulate(fault);
        self.changed.notify_one();
        Ok(())
    }
}

impl Sim {
    fn random(&mut self, below: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % u64::from(below.max(1))) as u32
    }

    fn signal(&self, signal: Signal) {
        // Canal cheio equivale a perder um evento: o núcleo percebe a lacuna e pede um snapshot.
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(signal);
        }
    }

    fn envelope(&mut self, event: Event) -> Envelope {
        self.seq += 1;
        Envelope { epoch: self.epoch, seq: self.seq, event }
    }

    fn emit(&mut self, event: Event) {
        let envelope = self.envelope(event);
        if self.connected {
            self.signal(Signal::Event(envelope));
        }
    }

    fn go(&mut self, phase: Phase, wait: Option<Duration>) {
        self.deadline = wait.map(|w| Instant::now() + w);
        self.phase = phase.clone();
        self.emit(Event::Phase { phase });
    }

    fn auto(&self, ms: u64) -> Duration {
        Duration::from_millis(ms / u64::from(self.speed))
    }

    fn wake(&mut self, now: Instant) {
        if self.reconnect_at.is_some_and(|t| t <= now) {
            self.reconnect_at = None;
            self.reconnect();
        }
        if self.deadline.is_some_and(|t| t <= now) {
            self.deadline = None;
            self.advance();
        }
    }

    fn reconnect(&mut self) {
        self.epoch += 1;
        self.seq = 0;
        self.connected = true;
        self.signal(Signal::Connected);
    }

    fn mode(&self) -> Mode {
        self.lobby.as_ref().map_or(Mode::Draft, |l| l.mode)
    }

    fn say(&mut self, chat: String, mine: bool, text: String) {
        let message = Message { id: self.next_message, friend_id: chat, mine, text, sent_at: now_ms() };
        self.next_message += 1;
        push_message(&mut self.messages, message.clone());
        self.emit(Event::Message { message });
    }

    /// Conversa da equipe, enquanto ela existe.
    fn team_chat(&self) -> Option<&str> {
        match &self.phase {
            Phase::ChampionSelect(s) => Some(&s.chat),
            Phase::Loading(m) => Some(&m.chat),
            _ => None,
        }
    }

    fn enter_lobby(&mut self, notice: Option<&str>) {
        if let Some(mut lobby) = self.lobby.clone() {
            lobby.notice = notice.map(Into::into);
            self.go(Phase::Lobby(lobby), None);
        }
    }

    /// Um prazo venceu.
    fn advance(&mut self) {
        match self.phase.clone() {
            Phase::Matchmaking(q) => {
                let now = now_ms();
                self.go(
                    Phase::ReadyCheck(ReadyCheck {
                        mode_label: q.mode_label,
                        started_at: now,
                        ends_at: now + READY_SECS * 1000,
                        accepted: false,
                    }),
                    Some(Duration::from_secs(READY_SECS)),
                );
            }
            Phase::ReadyCheck(r) if r.accepted => self.start_selection(),
            Phase::ReadyCheck(_) => {
                self.enter_lobby(Some("A partida não foi aceita a tempo. A fila foi encerrada."));
            }
            Phase::ChampionSelect(s) => self.advance_selection(s),
            Phase::Loading(mut m) => {
                m.started_at = now_ms();
                m.ends_at = None;
                self.go(Phase::InGame(m), Some(Duration::from_secs(MATCH_SECS)));
            }
            Phase::InGame(m) => self.finish(m),
            Phase::Home | Phase::Lobby(_) | Phase::PostGame(_) => {}
        }
    }

    fn start_selection(&mut self) {
        let party: Vec<String> =
            self.lobby.iter().flat_map(|l| &l.members).filter(|m| !m.me).map(|m| m.name.clone()).collect();
        let mut party = party.into_iter();
        let slots = (0..10)
            .map(|cell| Slot {
                // Desconhecidos permanecem anônimos, como na seleção ranqueada oficial.
                name: match cell {
                    MY_CELL => ME.into(),
                    0..5 => party.next().unwrap_or_else(|| format!("Aliado {}", cell + 1)),
                    _ => format!("Oponente {}", cell - 4),
                },
                role: ROLES[cell % 5],
                champion: None,
                skin: 0,
            })
            .collect();
        let now = now_ms();
        let chat = format!("team-{now}");
        self.go(
            Phase::ChampionSelect(ChampionSelect {
                step: Step::Ban,
                started_at: now,
                ends_at: now + BAN_SECS * 1000,
                slots,
                me: MY_CELL,
                turn: 0,
                active: None,
                bans: vec![],
                my_ban: None,
                hover: None,
                spells: ["SummonerFlash".into(), "SummonerDot".into()],
                rune_page: RUNE_PAGES[0].into(),
                rune_pages: RUNE_PAGES.map(Into::into).to_vec(),
                chat: chat.clone(),
            }),
            Some(Duration::from_secs(BAN_SECS)),
        );
        self.say(chat, false, "Boa sorte, time!".into());
    }

    fn free_champion(&mut self, s: &ChampionSelect, role: usize) -> String {
        let pool: Vec<&str> = POOL[role].iter().copied().filter(|id| !s.is_taken(id)).collect();
        match pool.len() {
            0 => catalog()
                .champions
                .iter()
                .find(|c| !s.is_taken(&c.id))
                .map(|c| c.id.clone())
                .unwrap_or_default(),
            n => pool[self.random(n as u32) as usize].into(),
        }
    }

    fn advance_selection(&mut self, mut s: ChampionSelect) {
        match s.step {
            Step::Ban => {
                for cell in 0..10 {
                    let ban =
                        if cell == s.me { s.my_ban.clone() } else { Some(self.free_champion(&s, cell % 5)) };
                    s.bans.push(ban);
                }
                s.hover = s.hover.filter(|h| !s.bans.iter().flatten().any(|b| b == h));
                s.step = Step::Pick;
                self.begin_turn(s);
            }
            Step::Pick if s.active == Some(s.me) && s.slots[s.me].champion.is_none() => {
                self.enter_lobby(Some(
                    "O tempo de escolha acabou. O app não escolhe por você, então a seleção foi cancelada.",
                ));
            }
            Step::Pick => {
                if let Some(cell) = s.active.filter(|&c| c != s.me) {
                    let id = self.free_champion(&s, cell % 5);
                    s.slots[cell].champion = Some(id);
                }
                s.turn += 1;
                self.begin_turn(s);
            }
            Step::Final => {
                let players = s
                    .slots
                    .iter()
                    .enumerate()
                    .map(|(cell, slot)| Player {
                        name: slot.name.clone(),
                        champion: slot.champion.clone().unwrap_or_default(),
                        skin: slot.skin,
                        ally: cell < 5,
                        me: cell == s.me,
                    })
                    .collect();
                let (now, wait) = (now_ms(), self.auto(6000));
                self.go(
                    Phase::Loading(Match {
                        started_at: now,
                        ends_at: Some(now + wait.as_millis() as u64),
                        mode: self.mode().label().into(),
                        chat: s.chat,
                        players,
                    }),
                    Some(wait),
                );
            }
        }
    }

    fn begin_turn(&mut self, mut s: ChampionSelect) {
        s.active = PICK_ORDER.get(s.turn).copied();
        let wait = match s.active {
            Some(cell) if cell == s.me => Duration::from_secs(PICK_SECS),
            Some(_) => self.auto(1100),
            None => {
                s.step = Step::Final;
                self.auto(FINAL_SECS * 1000)
            }
        };
        s.started_at = now_ms();
        s.ends_at = s.started_at + wait.as_millis() as u64;
        self.go(Phase::ChampionSelect(s), Some(wait));
    }

    fn finish(&mut self, m: Match) {
        let win = self.random(2) == 0;
        let players = m
            .players
            .into_iter()
            .map(|player| {
                let edge = if player.ally == win { 4 } else { 0 };
                let kills = self.random(9) + edge;
                PlayerResult {
                    player,
                    kills,
                    deaths: 2 + self.random(8),
                    assists: 2 + self.random(12),
                    damage: 9_000 + kills * 1_400 + self.random(6_000),
                    gold: 8_000 + kills * 450 + self.random(3_000),
                    cs: 40 + self.random(190),
                }
            })
            .collect();
        let played_at = now_ms();
        let result = MatchResult {
            id: format!("demo-{played_at}-{}", self.random(100_000)),
            played_at,
            duration_secs: 1_400 + self.random(900),
            mode: m.mode,
            win,
            players,
        };
        self.go(Phase::PostGame(result), None);
    }

    fn execute(&mut self, command: Command) -> Result<()> {
        if !self.connected {
            return Err(AppError::unavailable("Sem conexão. Tente de novo após reconectar."));
        }
        let wrong = || AppError::invalid("Esta ação não está disponível agora.");
        match command {
            Command::SendMessage { friend, text } => {
                let text = validate_message(&text)?.to_owned();
                if self.team_chat() != Some(&friend) && !self.friends.iter().any(|f| f.id == friend) {
                    return Err(AppError::invalid("Esta conversa não está disponível."));
                }
                self.say(friend, true, text);
                return Ok(());
            }
            Command::BuyDemo { champion, skin, currency } => {
                return self.store.buy(&champion, skin, currency);
            }
            Command::CreateLobby { mode } => {
                let (Phase::Home | Phase::Lobby(_)) = self.phase else { return Err(wrong()) };
                let mut members = self.lobby.take().map_or_else(
                    || vec![Member { id: "me".into(), name: ME.into(), me: true }],
                    |l| l.members,
                );
                members.truncate(mode.party_limit());
                self.lobby = Some(Lobby {
                    mode,
                    mode_label: mode.label().into(),
                    limit: mode.party_limit(),
                    members,
                    roles: [Role::Mid, Role::Fill],
                    notice: None,
                });
                self.enter_lobby(None);
                return Ok(());
            }
            _ => {}
        }
        match (self.phase.clone(), command) {
            (Phase::Lobby(_), Command::LeaveLobby) | (Phase::PostGame(_), Command::ReturnHome) => {
                self.lobby = None;
                self.go(Phase::Home, None);
            }
            (Phase::PostGame(_), Command::PlayAgain) => self.enter_lobby(None),
            (Phase::Lobby(mut lobby), Command::Invite { friend }) => {
                let friend = self
                    .friends
                    .iter()
                    .find(|f| f.id == friend && f.presence == Presence::Online)
                    .ok_or_else(|| AppError::invalid("Só amigos online podem ser convidados."))?;
                if lobby.members.iter().any(|m| m.id == friend.id) {
                    return Err(AppError::invalid("Este amigo já está no grupo."));
                }
                if lobby.members.len() >= lobby.limit {
                    return Err(AppError::invalid("O grupo está cheio para este modo."));
                }
                lobby.members.push(Member { id: friend.id.clone(), name: friend.name.clone(), me: false });
                self.lobby = Some(lobby);
                self.enter_lobby(None);
            }
            (Phase::Lobby(mut lobby), Command::Kick { member }) => {
                lobby.members.retain(|m| m.me || m.id != member);
                self.lobby = Some(lobby);
                self.enter_lobby(None);
            }
            (Phase::Lobby(mut lobby), Command::SetRoles { roles }) => {
                if roles[0] == roles[1] {
                    return Err(AppError::invalid("Escolha duas funções diferentes."));
                }
                lobby.roles = roles;
                self.lobby = Some(lobby);
                self.enter_lobby(None);
            }
            (Phase::Lobby(lobby), Command::StartQueue) => {
                let queue = Queue {
                    mode_label: lobby.mode_label,
                    started_at: now_ms(),
                    estimate_secs: 8,
                    members: lobby.members,
                    limit: lobby.limit,
                };
                let wait = self.auto(7000);
                self.go(Phase::Matchmaking(queue), Some(wait));
            }
            (Phase::Matchmaking(_), Command::CancelQueue)
            | (Phase::ReadyCheck(ReadyCheck { accepted: false, .. }), Command::DeclineMatch) => {
                self.enter_lobby(None);
            }
            // Clique repetido: já aceito, nada muda.
            (Phase::ReadyCheck(ReadyCheck { accepted: true, .. }), Command::AcceptMatch) => {}
            (Phase::ReadyCheck(mut r), Command::AcceptMatch) => {
                r.accepted = true;
                let wait = self.auto(1800);
                self.go(Phase::ReadyCheck(r), Some(wait));
            }
            (Phase::ChampionSelect(s), command) => self.select(s, command)?,
            (Phase::InGame(m), Command::EndDemoMatch) => self.finish(m),
            _ => return Err(wrong()),
        }
        Ok(())
    }

    fn select(&mut self, mut s: ChampionSelect, command: Command) -> Result<()> {
        // Ban e escolha encurtam a espera; ajustes mantêm o prazo corrente.
        let mut wait = self.deadline.map(|d| d.saturating_duration_since(Instant::now()));
        match command {
            Command::Hover { champion } => s.hover(champion)?,
            Command::Ban { champion } => {
                s.ban(champion)?;
                wait = Some(self.auto(1000));
            }
            Command::Pick { champion } => {
                s.pick(champion)?;
                wait = Some(self.auto(700));
            }
            Command::SetSpells { spells } => s.set_spells(spells)?,
            Command::SetRunes { page } => s.set_runes(page)?,
            Command::SetSkin { skin } => s.set_skin(skin)?,
            _ => return Err(AppError::invalid("Esta ação não está disponível agora.")),
        }
        self.go(Phase::ChampionSelect(s), wait);
        Ok(())
    }

    fn simulate(&mut self, fault: Fault) {
        match fault {
            Fault::Disconnect if self.connected => {
                self.connected = false;
                self.reconnect_at = Some(Instant::now() + RECONNECT);
                self.signal(Signal::Disconnected);
            }
            Fault::ToggleVersion if self.connected => {
                self.protocol = if self.protocol == PROTOCOL { PROTOCOL + 1 } else { PROTOCOL };
                self.reconnect();
            }
            Fault::OutOfOrder => {
                let event = Event::Friends { friends: self.friends.clone() };
                let first = self.envelope(event.clone());
                let second = self.envelope(event);
                if self.connected {
                    self.signal(Signal::Event(second));
                    self.signal(Signal::Event(first));
                }
            }
            Fault::Duplicate => {
                let envelope = self.envelope(Event::Friends { friends: self.friends.clone() });
                if self.connected {
                    self.signal(Signal::Event(envelope.clone()));
                    self.signal(Signal::Event(envelope));
                }
            }
            Fault::UnknownEvent => self.emit(Event::Unknown),
            Fault::Disconnect | Fault::ToggleVersion => {}
        }
    }
}
