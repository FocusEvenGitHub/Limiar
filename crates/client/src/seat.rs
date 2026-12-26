//! Uma conta aberta em uma janela: a conexão e o que ela já recebeu. O `World` é o dono e chama tudo sob a trava.
use std::time::Duration;
use tokio::{sync::mpsc, time::Instant};

use crate::{
    account::Account,
    core::{AppError, Envelope, Event, Fault, PROTOCOL, Phase, Result, Signal, Snapshot, now_ms},
    matchmaking::Invite,
    social::{Friend, Message, Presence, push_message},
};

const RECONNECT: Duration = Duration::from_secs(4);

pub(crate) struct Seat {
    pub account: Account,
    tx: mpsc::Sender<Signal>,
    connected: bool,
    protocol: u32,
    epoch: u64,
    seq: u64,
    phase: Phase,
    invites: Vec<Invite>,
    friends: Vec<Friend>,
    /// Amigo com a conversa aberta.
    chat: Option<String>,
    messages: Vec<Message>,
    next_message: u64,
    reconnect_at: Option<Instant>,
}

impl Seat {
    pub fn open(
        account: Account,
        phase: Phase,
        invites: Vec<Invite>,
        friends: Vec<Friend>,
    ) -> (Self, mpsc::Receiver<Signal>) {
        let (tx, rx) = mpsc::channel(256);
        let _ = tx.try_send(Signal::Connected);
        let seat = Self {
            account,
            tx,
            connected: true,
            protocol: PROTOCOL,
            epoch: 1,
            seq: 0,
            phase,
            invites,
            friends,
            chat: None,
            messages: vec![],
            next_message: 1,
            reconnect_at: None,
        };
        (seat, rx)
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        if !self.connected {
            return Err(AppError::unavailable("Cliente desconectado."));
        }
        Ok(Snapshot {
            protocol: self.protocol,
            epoch: self.epoch,
            seq: self.seq,
            phase: self.phase.clone(),
            friends: self.friends.clone(),
            invites: self.invites.clone(),
            chat: self.chat.clone(),
            messages: self.messages.clone(),
        })
    }

    pub fn due(&self) -> Option<Instant> {
        self.reconnect_at
    }

    fn signal(&self, signal: Signal) {
        // Canal cheio equivale a perder um evento: o núcleo percebe a lacuna e pede um snapshot.
        let _ = self.tx.try_send(signal);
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

    pub fn wake(&mut self, now: Instant) {
        if self.reconnect_at.is_some_and(|t| t <= now) {
            self.reconnect_at = None;
            self.reconnect();
        }
    }

    fn reconnect(&mut self) {
        self.epoch += 1;
        self.seq = 0;
        self.connected = true;
        self.signal(Signal::Connected);
    }

    /// Mensagem da equipe. Só existe em memória.
    pub fn say(&mut self, chat: String, sender: &str, mine: bool, text: String) {
        let (id, sender) = (self.next_message, Some(sender.to_owned()));
        self.next_message += 1;
        self.receive(Message { id, friend_id: chat, mine, sender, text, sent_at: now_ms() });
    }

    /// Mostra a fase, se mudou. Com o fim da partida, a conversa da equipe some.
    pub fn set_phase(&mut self, phase: Phase) {
        if self.phase == phase {
            return;
        }
        self.phase = phase.clone();
        self.emit(Event::Phase { phase });
        let open = [self.team_chat().map(str::to_owned), self.chat.clone()];
        let before = self.messages.len();
        self.messages.retain(|m| open.iter().flatten().any(|chat| *chat == m.friend_id));
        if self.messages.len() != before {
            self.emit(Event::Chat { chat: self.chat.clone(), messages: self.messages.clone() });
        }
    }

    pub fn set_invites(&mut self, invites: Vec<Invite>) {
        if self.invites != invites {
            self.invites = invites.clone();
            self.emit(Event::Invites { invites });
        }
    }

    /// O que os amigos veem.
    pub fn presence(&self) -> Presence {
        match self.phase {
            Phase::Home => Presence::Online,
            Phase::Lobby(_) | Phase::Matchmaking(_) | Phase::ReadyCheck(_) => Presence::InParty,
            Phase::ChampionSelect(_) | Phase::Loading(_) | Phase::PostGame(_) => Presence::InGame,
        }
    }

    /// Amigo que pode ser convidado agora.
    pub fn can_invite(&self, friend: &str) -> bool {
        self.friends.iter().any(|f| f.id == friend && f.presence == Presence::Online)
    }

    pub fn chat(&self) -> Option<&str> {
        self.chat.as_deref()
    }

    /// Atualiza a lista, se mudou.
    pub fn set_friends(&mut self, friends: Vec<Friend>) {
        if self.friends != friends {
            self.friends = friends.clone();
            self.emit(Event::Friends { friends });
        }
    }

    /// Troca a conversa aberta, sem mexer na da equipe.
    pub fn open_chat(&mut self, chat: Option<String>, conversation: Vec<Message>) {
        let team = self.team_chat().map(str::to_owned);
        self.messages.retain(|m| Some(&m.friend_id) == team.as_ref());
        self.messages.extend(conversation);
        self.chat = chat;
        self.emit(Event::Chat { chat: self.chat.clone(), messages: self.messages.clone() });
    }

    /// Mensagem da conversa aberta, já gravada.
    pub fn receive(&mut self, message: Message) {
        push_message(&mut self.messages, message.clone());
        self.emit(Event::Message { message });
    }

    /// Conversa da equipe, enquanto ela existe.
    pub fn team_chat(&self) -> Option<&str> {
        match &self.phase {
            Phase::ChampionSelect(s) => Some(&s.chat),
            Phase::Loading(m) => Some(&m.chat),
            _ => None,
        }
    }

    pub fn online(&self) -> Result<()> {
        if self.connected {
            Ok(())
        } else {
            Err(AppError::unavailable("Sem conexão. Tente de novo após reconectar."))
        }
    }

    pub fn simulate(&mut self, fault: Fault) {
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
