//! Máquina de estados da partida. É o único lugar que altera o estado exibido.
use serde::Serialize;

use crate::{
    account::Account,
    core::{Connection, Envelope, Event, PROTOCOL, Phase, Snapshot},
    matchmaking::Invite,
    social::{Friend, Message, push_message},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    /// Conta desta janela. `None` antes de entrar.
    pub account: Option<Account>,
    /// O banco não abriu: tudo some ao fechar o aplicativo.
    pub unsaved: bool,
    pub connection: Connection,
    pub phase: Phase,
    pub friends: Vec<Friend>,
    /// Convites recebidos que ainda valem.
    pub invites: Vec<Invite>,
    /// Amigo com a conversa aberta. `messages` só tem essa conversa e a da equipe.
    pub chat: Option<String>,
    pub messages: Vec<Message>,
    pub diagnostics: Diagnostics,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Diagnostics {
    pub applied: u64,
    pub stale: u64,
    pub unknown: u64,
    pub resyncs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Applied,
    Ignored,
    /// O evento não foi aplicado: só um snapshot restaura a coerência.
    NeedsSnapshot,
}

pub struct Machine {
    view: View,
    epoch: u64,
    seq: u64,
}

impl Machine {
    pub fn new(account: Option<Account>, unsaved: bool) -> Self {
        Self {
            view: View {
                account,
                unsaved,
                connection: Connection::Connecting,
                phase: Phase::Home,
                friends: Vec::new(),
                invites: Vec::new(),
                chat: None,
                messages: Vec::new(),
                diagnostics: Diagnostics::default(),
            },
            epoch: 0,
            seq: 0,
        }
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn disconnected(&mut self) {
        self.view.connection = Connection::Reconnecting;
    }

    pub fn apply(&mut self, envelope: Envelope) -> Outcome {
        if (envelope.epoch, envelope.seq) <= (self.epoch, self.seq) {
            self.view.diagnostics.stale += 1;
            return Outcome::Ignored;
        }
        if envelope.epoch != self.epoch || envelope.seq != self.seq + 1 {
            return Outcome::NeedsSnapshot;
        }
        match envelope.event {
            Event::Phase { phase } => {
                if !can_follow(&self.view.phase, &phase) {
                    return Outcome::NeedsSnapshot;
                }
                self.view.phase = phase;
            }
            Event::Friends { friends } => self.view.friends = friends,
            Event::Invites { invites } => self.view.invites = invites,
            Event::Message { message } => push_message(&mut self.view.messages, message),
            Event::Chat { chat, messages } => {
                self.view.chat = chat;
                self.view.messages = messages;
            }
            Event::Unknown => {
                self.seq = envelope.seq;
                self.view.diagnostics.unknown += 1;
                return Outcome::Ignored;
            }
        }
        self.seq = envelope.seq;
        self.view.diagnostics.applied += 1;
        Outcome::Applied
    }

    /// Troca o estado inteiro. Um snapshot mais antigo que o estado atual é descartado.
    pub fn restore(&mut self, snapshot: Snapshot) {
        if (snapshot.epoch, snapshot.seq) < (self.epoch, self.seq) {
            self.view.diagnostics.stale += 1;
            return;
        }
        if snapshot.protocol != PROTOCOL {
            self.view.connection = Connection::Incompatible;
            return;
        }
        self.epoch = snapshot.epoch;
        self.seq = snapshot.seq;
        self.view.connection = Connection::Connected;
        self.view.phase = snapshot.phase;
        self.view.friends = snapshot.friends;
        self.view.invites = snapshot.invites;
        self.view.chat = snapshot.chat;
        self.view.messages = snapshot.messages;
        self.view.diagnostics.resyncs += 1;
    }
}

fn can_follow(from: &Phase, to: &Phase) -> bool {
    use Phase::*;
    matches!(
        (from, to),
        (Home, Home | Lobby(_))
            | (Lobby(_), Lobby(_) | Home | Matchmaking(_) | ReadyCheck(_) | ChampionSelect(_))
            | (Matchmaking(_), Matchmaking(_) | Lobby(_) | Home | ReadyCheck(_))
            | (ReadyCheck(_), ReadyCheck(_) | Matchmaking(_) | Lobby(_) | Home | ChampionSelect(_))
            | (ChampionSelect(_), ChampionSelect(_) | Matchmaking(_) | Lobby(_) | Home | Loading(_))
            | (Loading(_), Loading(_) | PostGame(_))
            | (PostGame(_), PostGame(_) | Home | Lobby(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::MatchResult,
        matchmaking::Queue,
        social::{Presence, Relation},
    };

    fn queue() -> Phase {
        Phase::Matchmaking(Queue {
            mode_label: "x".into(),
            started_at: 0,
            estimate_secs: 1,
            members: vec![],
            limit: 5,
            notice: None,
        })
    }
    fn result() -> Phase {
        Phase::PostGame(MatchResult {
            id: "m".into(),
            played_at: 0,
            duration_secs: 1,
            mode: "x".into(),
            win: true,
            players: vec![],
            reward: None,
            ranking: None,
            seed: None,
            honor: None,
        })
    }
    fn snapshot(epoch: u64, seq: u64, phase: Phase) -> Snapshot {
        Snapshot {
            protocol: PROTOCOL,
            epoch,
            seq,
            phase,
            friends: vec![],
            invites: vec![],
            chat: None,
            messages: vec![],
        }
    }
    fn at(epoch: u64, seq: u64, event: Event) -> Envelope {
        Envelope { epoch, seq, event }
    }
    fn friends(name: &str) -> Event {
        Event::Friends {
            friends: vec![Friend {
                id: "f".into(),
                name: name.into(),
                relation: Relation::Friend,
                presence: Presence::Online,
                unread: 0,
            }],
        }
    }
    fn machine() -> Machine {
        let mut m = Machine::new(None, false);
        m.restore(snapshot(1, 10, Phase::Home));
        m
    }

    #[test]
    fn drops_duplicates_and_late_events() {
        let mut m = machine();
        assert_eq!(m.apply(at(1, 11, friends("novo"))), Outcome::Applied);
        assert_eq!(m.apply(at(1, 11, friends("repetido"))), Outcome::Ignored);
        assert_eq!(m.apply(at(1, 9, friends("velho"))), Outcome::Ignored);
        assert_eq!(m.apply(at(0, 99, friends("conexão antiga"))), Outcome::Ignored);
        assert_eq!(m.view().friends[0].name, "novo");
        assert_eq!(m.view().diagnostics.stale, 3);
    }

    #[test]
    fn gap_new_epoch_and_impossible_transition_need_a_snapshot() {
        let mut m = machine();
        let before = m.view().clone();
        assert_eq!(m.apply(at(1, 12, friends("x"))), Outcome::NeedsSnapshot);
        assert_eq!(m.apply(at(2, 1, friends("x"))), Outcome::NeedsSnapshot);
        assert_eq!(m.apply(at(1, 11, Event::Phase { phase: result() })), Outcome::NeedsSnapshot);
        assert_eq!(*m.view(), before);
        m.restore(snapshot(1, 12, result()));
        assert_eq!(m.view().phase, result());
    }

    #[test]
    fn old_snapshot_never_overwrites_newer_state() {
        let mut m = machine();
        m.restore(snapshot(2, 1, queue()));
        m.restore(snapshot(1, 50, Phase::Home));
        assert_eq!(m.view().phase, queue());
    }

    #[test]
    fn unknown_event_is_counted_and_does_not_open_a_gap() {
        let mut m = machine();
        let raw = r#"{"epoch":1,"seq":11,"event":{"type":"futuro","campo":[1]}}"#;
        assert_eq!(m.apply(serde_json::from_str(raw).unwrap()), Outcome::Ignored);
        assert_eq!(m.apply(at(1, 12, friends("ok"))), Outcome::Applied);
        assert_eq!(m.view().diagnostics.unknown, 1);
    }

    #[test]
    fn disconnect_keeps_the_screen_and_incompatible_version_keeps_the_state() {
        let mut m = machine();
        m.restore(snapshot(2, 1, queue()));
        m.disconnected();
        assert_eq!(m.view().phase, queue());
        assert_eq!(m.view().connection, Connection::Reconnecting);
        m.restore(Snapshot { protocol: PROTOCOL + 1, ..snapshot(3, 1, Phase::Home) });
        assert_eq!(m.view().phase, queue());
        assert_eq!(m.view().connection, Connection::Incompatible);
    }
}
