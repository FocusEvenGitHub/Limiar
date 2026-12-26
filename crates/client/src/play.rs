//! Grupos, convites, fila e partidas em andamento. Não conhece janelas nem banco: o `World` chama tudo sob a trava.
use std::{
    collections::{BTreeMap, HashMap},
    time::Duration,
};
use tokio::time::Instant;

use crate::{
    account::{Account, AccountId},
    bots,
    champion_select::{Cell, Draft, RUNE_PAGES, Step, seen_from},
    core::{AppError, Command, Match, MatchResult, Phase, PlayerResult, Result, now_ms},
    matchmaking::{Invite, Lobby, Member, Mode, Queue, ROLES, ReadyCheck, Role, assign, form},
};

const INVITE: Duration = Duration::from_secs(30);
const READY: Duration = Duration::from_secs(12);
const BAN: Duration = Duration::from_secs(30);
const PICK: Duration = Duration::from_secs(30);
/// Esperas que não dependem de ninguém, em milissegundos. `speed` as encurta.
const FILL_MS: u64 = 8_000;
const FINAL_MS: u64 = 15_000;
const LOADING_MS: u64 = 6_000;

struct Guest {
    account: Account,
    roles: [Role; 2],
    notice: Option<String>,
}

enum Status {
    Idle,
    /// Depois de `fill_at`, aceita simulados.
    Searching {
        fill_at: Instant,
    },
    Playing,
}

struct Party {
    mode: Mode,
    /// O primeiro lidera.
    members: Vec<Guest>,
    status: Status,
    /// Entrada na fila. Uma partida cancelada não a altera.
    since: u64,
}

struct Invitation {
    party: u64,
    from: String,
    to: AccountId,
    expires: Instant,
    ends_at: u64,
}

#[derive(PartialEq)]
enum Stage {
    Ready,
    Select,
    Loading,
}

struct Game {
    mode: Mode,
    parties: Vec<u64>,
    stage: Stage,
    draft: Draft,
    deadline: Instant,
}

impl Game {
    fn wait(&mut self, now: Instant, wait: Duration) {
        self.deadline = now + wait;
        self.draft.started_at = now_ms();
        self.draft.ends_at = self.draft.started_at + wait.as_millis() as u64;
    }

    /// Contas que ainda não fizeram algo.
    fn missing(&self, done: impl Fn(&Cell) -> bool) -> Vec<AccountId> {
        self.draft.cells.iter().filter(|c| !done(c)).filter_map(|c| c.account).collect()
    }
}

/// Quem interrompeu a partida, o que essa pessoa lê e o que o grupo dela lê depois do nome.
struct Blame<'a> {
    accounts: &'a [AccountId],
    own: Option<&'a str>,
    others: &'a str,
}

/// O resultado de uma partida para uma das contas.
pub(crate) struct Finished {
    pub account: AccountId,
    pub mode: Mode,
    pub result: MatchResult,
}

pub(crate) struct Play {
    parties: BTreeMap<u64, Party>,
    invites: Vec<Invitation>,
    games: BTreeMap<u64, Game>,
    /// Resultados à vista, até a pessoa sair da tela.
    results: HashMap<AccountId, (Mode, MatchResult)>,
    next: u64,
    speed: u32,
    rng: u64,
}

fn wrong() -> AppError {
    AppError::invalid("Esta ação não está disponível agora.")
}

fn team_chat(game: u64, cell: usize) -> String {
    format!("team-{game}-{}", cell / 5)
}

impl Play {
    pub fn new(seed: u64, speed: u32) -> Self {
        Self {
            parties: BTreeMap::new(),
            invites: vec![],
            games: BTreeMap::new(),
            results: HashMap::new(),
            next: 1,
            speed: speed.max(1),
            rng: seed | 1,
        }
    }

    fn random(&mut self, below: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % u64::from(below.max(1))) as u32
    }

    fn auto(&self, ms: u64) -> Duration {
        Duration::from_millis(ms / u64::from(self.speed))
    }

    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    fn party_of(&self, id: AccountId) -> Option<(u64, &Party)> {
        self.parties.iter().find(|(_, p)| p.members.iter().any(|m| m.account.id == id)).map(|(k, p)| (*k, p))
    }

    fn game_of(&self, id: AccountId) -> Option<(u64, usize)> {
        self.games.iter().find_map(|(key, game)| {
            game.draft.cells.iter().position(|c| c.account == Some(id)).map(|cell| (*key, cell))
        })
    }

    /// Próximo prazo a vencer.
    pub fn due(&self) -> Option<Instant> {
        let fill = self.parties.values().filter_map(|p| match p.status {
            Status::Searching { fill_at } => Some(fill_at),
            _ => None,
        });
        fill.chain(self.invites.iter().map(|i| i.expires))
            .chain(self.games.values().map(|g| g.deadline))
            .min()
    }

    // ---- O que cada conta vê ----

    pub fn phase(&self, me: AccountId) -> Phase {
        if let Some((key, cell)) = self.game_of(me) {
            let game = &self.games[&key];
            let draft = &game.draft;
            return match game.stage {
                Stage::Ready => Phase::ReadyCheck(ReadyCheck {
                    mode_label: game.mode.label().into(),
                    started_at: draft.started_at,
                    ends_at: draft.ends_at,
                    accepted: draft.cells[cell].accepted,
                    ready: draft.cells.iter().filter(|c| c.accepted).count(),
                }),
                Stage::Select => Phase::ChampionSelect(draft.view(cell, team_chat(key, cell))),
                Stage::Loading => Phase::Loading(Match {
                    started_at: draft.started_at,
                    ends_at: draft.ends_at,
                    mode: game.mode.label().into(),
                    chat: team_chat(key, cell),
                    players: draft.players(cell),
                }),
            };
        }
        if let Some((_, result)) = self.results.get(&me) {
            return Phase::PostGame(result.clone());
        }
        let Some((key, party)) = self.party_of(me) else { return Phase::Home };
        let members = party.members.iter().enumerate().map(|(i, m)| Member {
            id: m.account.id.to_string(),
            name: m.account.name.clone(),
            me: m.account.id == me,
            leader: i == 0,
            roles: m.roles,
        });
        let (mode, members) = (party.mode, members.collect());
        let notice = party.members.iter().find(|m| m.account.id == me).and_then(|m| m.notice.clone());
        let (mode_label, limit) = (mode.label().into(), mode.party_limit());
        if let Status::Searching { .. } = party.status {
            let estimate_secs = (FILL_MS / 1000) as u32;
            Phase::Matchmaking(Queue {
                mode_label,
                started_at: party.since,
                estimate_secs,
                members,
                limit,
                notice,
            })
        } else {
            let pending = self.invites.iter().filter(|i| i.party == key);
            let invited = pending.map(|i| i.to.to_string()).collect();
            Phase::Lobby(Lobby { mode, mode_label, limit, members, invited, notice })
        }
    }

    pub fn invites(&self, me: AccountId) -> Vec<Invite> {
        let mine = self.invites.iter().filter(|i| i.to == me);
        mine.filter_map(|i| {
            let mode_label = self.parties.get(&i.party)?.mode.label().into();
            Some(Invite { party: i.party.to_string(), from: i.from.clone(), mode_label, ends_at: i.ends_at })
        })
        .collect()
    }

    /// Quem lê a conversa da equipe de `me`.
    pub fn team(&self, me: AccountId) -> Vec<AccountId> {
        let Some((key, cell)) = self.game_of(me) else { return vec![] };
        self.games[&key]
            .draft
            .cells
            .chunks(5)
            .nth(cell / 5)
            .unwrap_or_default()
            .iter()
            .filter_map(|c| c.account)
            .collect()
    }

    /// Campeão já confirmado na seleção.
    pub fn champion(&self, me: AccountId) -> Option<String> {
        self.game_of(me).and_then(|(key, cell)| self.games[&key].draft.cells[cell].champion.clone())
    }

    // ---- Comandos ----

    pub fn execute(&mut self, me: &Account, command: Command) -> Result<()> {
        let now = Instant::now();
        if let Command::AnswerInvite { party, accept } = command {
            return self.answer(me, &party, accept);
        }
        if let Some((key, cell)) = self.game_of(me.id) {
            return self.play(me.id, key, cell, command, now);
        }
        if let Some(&(mode, _)) = self.results.get(&me.id) {
            match command {
                Command::ReturnHome => self.leave(me),
                Command::PlayAgain if self.party_of(me.id).is_none() => self.gather(me, mode),
                Command::PlayAgain => {}
                _ => return Err(wrong()),
            }
            self.results.remove(&me.id);
            return Ok(());
        }
        let Some((key, _)) = self.party_of(me.id) else {
            let Command::CreateLobby { mode } = command else { return Err(wrong()) };
            self.gather(me, mode);
            return Ok(());
        };
        self.lobby(me, key, command, now)
    }

    fn gather(&mut self, me: &Account, mode: Mode) {
        let key = self.id();
        let members = vec![Guest { account: me.clone(), roles: [Role::Mid, Role::Fill], notice: None }];
        self.parties.insert(key, Party { mode, members, status: Status::Idle, since: 0 });
    }

    fn answer(&mut self, me: &Account, party: &str, accept: bool) -> Result<()> {
        let invited = |i: &Invitation| i.to == me.id && i.party.to_string() == party;
        let gone = || AppError::invalid("Este convite não vale mais.");
        let key = self.invites.iter().find(|i| invited(i)).ok_or_else(gone)?.party;
        if accept {
            if self.party_of(me.id).is_some()
                || self.game_of(me.id).is_some()
                || self.results.contains_key(&me.id)
            {
                return Err(AppError::invalid("Saia do grupo ou da partida atual antes de aceitar."));
            }
            let party = self.parties.get_mut(&key).ok_or_else(gone)?;
            if !matches!(party.status, Status::Idle) {
                return Err(gone());
            }
            if party.members.len() >= party.mode.party_limit() {
                return Err(AppError::invalid("O grupo já está cheio."));
            }
            party.members.push(Guest { account: me.clone(), roles: [Role::Mid, Role::Fill], notice: None });
        }
        self.invites.retain(|i| !invited(i));
        Ok(())
    }

    fn lobby(&mut self, me: &Account, key: u64, command: Command, now: Instant) -> Result<()> {
        let fill_at = now + self.auto(FILL_MS);
        let party = self.parties.get_mut(&key).ok_or_else(wrong)?;
        let watching = party.members.iter().find(|m| self.results.contains_key(&m.account.id));
        let watching = watching.map(|m| m.account.name.clone());
        let idle = matches!(party.status, Status::Idle);
        let leader = party.members[0].account.id == me.id;
        let mine = party.members.iter_mut().find(|m| m.account.id == me.id).ok_or_else(wrong)?;
        match command {
            Command::LeaveLobby => {
                self.leave(me);
                return Ok(());
            }
            Command::SetRoles { roles } if idle => {
                if roles[0] == roles[1] {
                    return Err(AppError::invalid("Escolha duas funções diferentes."));
                }
                mine.roles = roles;
                mine.notice = None;
                return Ok(());
            }
            Command::CreateLobby { .. }
            | Command::Kick { .. }
            | Command::Invite { .. }
            | Command::StartQueue
            | Command::CancelQueue
                if !leader =>
            {
                return Err(AppError::invalid("Só quem lidera o grupo pode fazer isso."));
            }
            _ => {}
        }
        match command {
            Command::CreateLobby { mode } if idle => {
                if party.members.len() > mode.party_limit() {
                    let message =
                        format!("{} aceita no máximo {} pessoas.", mode.label(), mode.party_limit());
                    return Err(AppError::invalid(message));
                }
                party.mode = mode;
            }
            Command::Kick { member } if idle && member != me.id.to_string() => {
                party.members.retain(|m| m.account.id.to_string() != member);
            }
            Command::Invite { friend } if idle => {
                let to = friend.parse().map_err(|_| wrong())?;
                if party.members.len() >= party.mode.party_limit() {
                    return Err(AppError::invalid("O grupo já está cheio."));
                }
                let known = party.members.iter().any(|m| m.account.id == to)
                    || self.invites.iter().any(|i| i.party == key && i.to == to);
                if !known {
                    let ends_at = now_ms() + INVITE.as_millis() as u64;
                    let (from, expires) = (me.name.clone(), now + INVITE);
                    self.invites.push(Invitation { party: key, from, to, expires, ends_at });
                }
            }
            Command::StartQueue if idle => {
                if let Some(name) = watching {
                    return Err(AppError::invalid(format!("{name} ainda está vendo o resultado.")));
                }
                party.status = Status::Searching { fill_at };
                party.since = now_ms();
                party.members.iter_mut().for_each(|m| m.notice = None);
                self.invites.retain(|i| i.party != key);
                self.form(now);
            }
            Command::CancelQueue if matches!(party.status, Status::Searching { .. }) => {
                party.status = Status::Idle;
                party.members.iter_mut().for_each(|m| m.notice = None);
            }
            _ => return Err(wrong()),
        }
        Ok(())
    }

    fn play(&mut self, me: AccountId, key: u64, cell: usize, command: Command, now: Instant) -> Result<()> {
        let (settle, confirm) = (self.auto(1000), self.auto(700));
        let game = self.games.get_mut(&key).ok_or_else(wrong)?;
        let draft = &mut game.draft;
        match (&game.stage, command) {
            (Stage::Ready, Command::AcceptMatch) => {
                // Clique repetido: já aceito, nada muda.
                if !std::mem::replace(&mut draft.cells[cell].accepted, true)
                    && draft.cells.iter().all(|c| c.accepted)
                {
                    game.deadline = now + settle;
                }
            }
            (Stage::Ready, Command::DeclineMatch) if !draft.cells[cell].accepted => {
                let others = "recusou a partida. A fila foi encerrada.";
                self.cancel(key, Blame { accounts: &[me], own: None, others }, now);
            }
            (Stage::Select, command) => match command {
                Command::Hover { champion } => draft.hover(cell, champion)?,
                // Banir e escolher encurtam a espera; ajustes mantêm o prazo corrente.
                Command::Ban { champion } => {
                    draft.ban(cell, champion)?;
                    if game.missing(|c| c.ban.is_some()).is_empty() {
                        game.deadline = game.deadline.min(now + settle);
                    }
                }
                Command::Pick { champion } => {
                    draft.pick(cell, champion)?;
                    game.deadline = game.deadline.min(now + confirm);
                }
                Command::SetSpells { spells } => draft.set_spells(cell, spells)?,
                Command::SetRunes { page } => draft.set_runes(cell, page)?,
                Command::SetSkin { skin } => draft.set_skin(cell, skin)?,
                _ => return Err(wrong()),
            },
            _ => return Err(wrong()),
        }
        Ok(())
    }

    // ---- Saídas ----

    /// Sai do grupo. A liderança passa a quem entrou primeiro; na fila, o grupo todo sai dela.
    fn leave(&mut self, me: &Account) {
        let Some((key, _)) = self.party_of(me.id) else { return };
        let Some(party) = self.parties.get_mut(&key) else { return };
        party.members.retain(|m| m.account.id != me.id);
        if let Status::Searching { .. } = party.status {
            party.status = Status::Idle;
            for m in &mut party.members {
                m.notice = Some(format!("{} saiu do grupo. A fila foi encerrada.", me.name));
            }
        }
        if party.members.is_empty() {
            self.parties.remove(&key);
            self.invites.retain(|i| i.party != key);
        }
    }

    /// A janela fechou. Antes do carregamento, a partida é cancelada; depois, ela termina e entra no histórico.
    pub fn close(&mut self, me: &Account) {
        if let Some((key, _)) = self.game_of(me.id)
            && self.games[&key].stage != Stage::Loading
        {
            let blame = Blame { accounts: &[me.id], own: None, others: "saiu. A partida foi cancelada." };
            self.cancel(key, blame, Instant::now());
        }
        self.leave(me);
        self.results.remove(&me.id);
        self.invites.retain(|i| i.to != me.id);
    }

    /// A conta foi excluída: o lugar dela em um carregamento fica sem dono.
    pub fn forget(&mut self, me: AccountId) {
        for cell in self.games.values_mut().flat_map(|g| &mut g.draft.cells) {
            cell.account = cell.account.filter(|id| *id != me);
        }
    }

    /// Fim da amizade: os convites entre as duas contas deixam de valer.
    pub fn uninvite(&mut self, a: AccountId, b: AccountId) {
        let parties = &self.parties;
        let leads = |key, id| parties.get(&key).is_some_and(|p: &Party| p.members[0].account.id == id);
        self.invites.retain(|i| !((i.to == a && leads(i.party, b)) || (i.to == b && leads(i.party, a))));
    }

    /// O grupo de quem interrompeu volta ao lobby. Os outros voltam à fila, com o tempo de espera que tinham.
    fn cancel(&mut self, key: u64, blame: Blame<'_>, now: Instant) {
        let Some(game) = self.games.remove(&key) else { return };
        let fill_at = now + self.auto(FILL_MS);
        for key in game.parties {
            let Some(party) = self.parties.get_mut(&key) else { continue };
            let guilty = party.members.iter().find(|m| blame.accounts.contains(&m.account.id));
            if let Some(name) = guilty.map(|m| m.account.name.clone()) {
                party.status = Status::Idle;
                for m in &mut party.members {
                    m.notice = if blame.accounts.contains(&m.account.id) {
                        blame.own.map(Into::into)
                    } else {
                        Some(format!("{name} {}", blame.others))
                    };
                }
            } else {
                party.status = Status::Searching { fill_at };
                for m in &mut party.members {
                    m.notice = Some("Alguém não seguiu na partida. A busca continua.".into());
                }
            }
        }
        self.form(now);
    }

    // ---- Tempo ----

    /// Resolve os prazos vencidos. Devolve os resultados das partidas que terminaram, para serem gravados.
    pub fn wake(&mut self, now: Instant) -> Vec<Finished> {
        self.invites.retain(|i| i.expires > now);
        let due: Vec<u64> = self.games.iter().filter(|(_, g)| g.deadline <= now).map(|(k, _)| *k).collect();
        let finished = due.into_iter().flat_map(|key| self.advance(key, now)).collect();
        self.form(now);
        finished
    }

    /// Mostra um resultado já gravado.
    pub fn show(&mut self, account: AccountId, mode: Mode, result: MatchResult) {
        self.results.insert(account, (mode, result));
    }

    /// Forma todas as partidas possíveis, modo a modo.
    fn form(&mut self, now: Instant) {
        for mode in [Mode::Draft, Mode::RankedSolo, Mode::RankedFlex, Mode::Aram] {
            loop {
                let waiting = self.parties.iter().filter(|(_, p)| p.mode == mode);
                let mut queue: Vec<_> = waiting
                    .filter_map(|(key, p)| match p.status {
                        Status::Searching { fill_at } => {
                            Some((p.since, *key, p.members.len(), fill_at <= now))
                        }
                        _ => None,
                    })
                    .collect();
                queue.sort_unstable();
                let sizes: Vec<_> = queue.iter().map(|q| q.2).collect();
                let Some(teams) = form(&sizes, queue.iter().any(|q| q.3)) else { break };
                let placed = queue.iter().zip(teams).filter_map(|(q, team)| Some((q.1, team?))).collect();
                self.begin(mode, placed, now);
            }
        }
    }

    fn begin(&mut self, mode: Mode, placed: Vec<(u64, usize)>, now: Instant) {
        let mut cells: Vec<Cell> = (0..10)
            .map(|i| {
                let other = ["Teleport", "Smite", "Dot", "Heal", "Exhaust"][i % 5];
                Cell {
                    account: None,
                    name: bots::name(i),
                    role: ROLES[i % 5],
                    accepted: true,
                    champion: None,
                    skin: 0,
                    ban: None,
                    hover: None,
                    spells: ["SummonerFlash".into(), format!("Summoner{other}")],
                    rune_page: RUNE_PAGES[[0, 0, 1, 0, 3][i % 5]].into(),
                }
            })
            .collect();
        for team in 0..2 {
            let mut people = vec![];
            for (key, _) in placed.iter().filter(|(_, t)| *t == team) {
                if let Some(party) = self.parties.get_mut(key) {
                    party.status = Status::Playing;
                    people.extend(party.members.iter().map(|m| (m.account.clone(), m.roles)));
                }
            }
            let wishes: Vec<_> = people.iter().map(|p| p.1).collect();
            for ((account, _), role) in people.into_iter().zip(assign(&wishes)) {
                let cell = &mut cells[team * 5 + role];
                cell.account = Some(account.id);
                cell.name = account.name;
                cell.accepted = false;
                cell.spells = ["SummonerFlash".into(), "SummonerDot".into()];
                cell.rune_page = RUNE_PAGES[0].into();
            }
        }
        let draft = Draft { cells, step: Step::Ban, turn: 0, started_at: 0, ends_at: 0 };
        let parties = placed.into_iter().map(|(key, _)| key).collect();
        let mut game = Game { mode, parties, stage: Stage::Ready, draft, deadline: now };
        game.wait(now, READY);
        let key = self.id();
        self.games.insert(key, game);
    }

    /// Um prazo da partida venceu.
    fn advance(&mut self, key: u64, now: Instant) -> Vec<Finished> {
        let Some(mut game) = self.games.remove(&key) else { return vec![] };
        let missing = match (&game.stage, game.draft.step) {
            (Stage::Ready, _) => game.missing(|c| c.accepted),
            (Stage::Select, Step::Pick) => {
                let picking = game.draft.active().map(|cell| &game.draft.cells[cell]);
                picking.filter(|c| c.champion.is_none()).and_then(|c| c.account).into_iter().collect()
            }
            _ => vec![],
        };
        if !missing.is_empty() {
            let (own, others) = if game.stage == Stage::Ready {
                (
                    "A partida não foi aceita a tempo. A fila foi encerrada.",
                    "não aceitou a tempo. A fila foi encerrada.",
                )
            } else {
                (
                    "O tempo de escolha acabou. O app não escolhe por você, então a seleção foi cancelada.",
                    "não escolheu a tempo. A seleção foi cancelada.",
                )
            };
            self.games.insert(key, game);
            self.cancel(key, Blame { accounts: &missing, own: Some(own), others }, now);
            return vec![];
        }
        match (&game.stage, game.draft.step) {
            (Stage::Ready, _) => {
                game.stage = Stage::Select;
                game.wait(now, BAN);
            }
            (Stage::Select, Step::Ban) => {
                for cell in 0..10 {
                    if game.draft.cells[cell].account.is_none() {
                        game.draft.cells[cell].ban = Some(self.free_champion(&game.draft, cell % 5));
                    }
                    // O campeão marcado era o alvo do banimento, não uma intenção de escolha.
                    game.draft.cells[cell].hover = None;
                }
                game.draft.step = Step::Pick;
                self.begin_turn(&mut game, now);
            }
            (Stage::Select, Step::Pick) => {
                if let Some(cell) = game.draft.active().filter(|&c| game.draft.cells[c].account.is_none()) {
                    game.draft.cells[cell].champion = Some(self.free_champion(&game.draft, cell % 5));
                }
                game.draft.turn += 1;
                self.begin_turn(&mut game, now);
            }
            (Stage::Select, Step::Final) => {
                game.stage = Stage::Loading;
                game.wait(now, self.auto(LOADING_MS));
            }
            (Stage::Loading, _) => return self.finish(&game),
        }
        self.games.insert(key, game);
        vec![]
    }

    fn begin_turn(&mut self, game: &mut Game, now: Instant) {
        let wait = match game.draft.active() {
            Some(cell) if game.draft.cells[cell].account.is_some() => PICK,
            Some(_) => self.auto(1100),
            None => {
                game.draft.step = Step::Final;
                self.auto(FINAL_MS)
            }
        };
        game.wait(now, wait);
    }

    fn free_champion(&mut self, draft: &Draft, role: usize) -> String {
        let any = || bots::POOL.iter().copied().flatten();
        let mut pool: Vec<&str> = bots::POOL[role].iter().copied().filter(|id| !draft.is_taken(id)).collect();
        if pool.is_empty() {
            pool = any().copied().filter(|id| !draft.is_taken(id)).collect();
        }
        pool[self.random(pool.len() as u32) as usize].into()
    }

    /// Um só resultado, visto por cada conta a partir do próprio time.
    fn finish(&mut self, game: &Game) -> Vec<Finished> {
        for key in &game.parties {
            if let Some(party) = self.parties.get_mut(key) {
                party.status = Status::Idle;
            }
        }
        let won = self.random(2) as usize;
        let scores: Vec<_> = (0..10)
            .map(|cell| {
                let kills = self.random(9) + if cell / 5 == won { 4 } else { 0 };
                PlayerResult {
                    player: game.draft.players(cell).swap_remove(seen_from(cell, cell)),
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
        let (id, duration_secs) =
            (format!("demo-{played_at}-{}", self.random(100_000)), 1_400 + self.random(900));
        let accounts = game.draft.cells.iter().enumerate().filter_map(|(cell, c)| Some((cell, c.account?)));
        accounts
            .map(|(cell, account)| {
                let players = game.draft.players(cell).into_iter().enumerate();
                let players = players
                    .map(|(i, player)| PlayerResult { player, ..scores[seen_from(cell, i)].clone() })
                    .collect();
                let result = MatchResult {
                    id: id.clone(),
                    played_at,
                    duration_secs,
                    mode: game.mode.label().into(),
                    win: cell / 5 == won,
                    players,
                    reward: None,
                };
                Finished { account, mode: game.mode, result }
            })
            .collect()
    }
}
