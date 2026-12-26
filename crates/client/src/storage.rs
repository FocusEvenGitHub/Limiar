//! SQLite local: contas, ajustes, histórico, extrato, itens, amizades e conversas entre amigos. Da senha, só o hash.
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, TryLockError},
    path::Path,
    sync::{Mutex, MutexGuard},
};

use crate::{
    account::{Account, AccountId},
    collection::{Honors, Ranking},
    core::{AppError, Honor, MatchResult, Result, now_ms},
    matchmaking::Mode,
    progress::{Progress, RP_PER_LEVEL, RankChange, Reward, START_IP, START_RP, rank, reward, tier},
    social::{CHAT_CAPACITY, FRIEND_LIMIT, Message, REQUEST_LIMIT, Relation},
    store::{Currency, Owned, starters},
};

pub const HISTORY_LIMIT: u32 = 200;
const STATEMENT_LIMIT: u32 = 50;

/// Cada item é uma versão do schema. Só acrescente ao fim.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);
    CREATE TABLE matches (id TEXT PRIMARY KEY, played_at INTEGER NOT NULL, json TEXT NOT NULL);
    CREATE INDEX matches_played_at ON matches (played_at DESC);
",
    // `settings` passa a ser o ajuste do computador, antes do login. `matches` espera a primeira conta.
    "
    CREATE TABLE accounts (
        id INTEGER PRIMARY KEY, name TEXT NOT NULL, name_key TEXT NOT NULL UNIQUE,
        password_hash TEXT NOT NULL, created_at INTEGER NOT NULL);
    CREATE TABLE account_settings (
        account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE, json TEXT NOT NULL);
    CREATE TABLE history (
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        match_id TEXT NOT NULL, played_at INTEGER NOT NULL, json TEXT NOT NULL,
        PRIMARY KEY (account_id, match_id));
    CREATE INDEX history_played_at ON history (account_id, played_at DESC);
",
    // Contas que já existiam recebem os valores iniciais. O saldo é sempre a soma do extrato.
    "
    CREATE TABLE ledger (
        id INTEGER PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (kind IN ('ip', 'rp', 'xp')),
        amount INTEGER NOT NULL CHECK (amount <> 0),
        reason TEXT NOT NULL, ref TEXT NOT NULL, created_at INTEGER NOT NULL,
        UNIQUE (account_id, kind, reason, ref));
    INSERT INTO ledger (account_id, kind, amount, reason, ref, created_at)
        SELECT id, 'ip', 1500, 'start', '', strftime('%s', 'now') * 1000 FROM accounts;
    INSERT INTO ledger (account_id, kind, amount, reason, ref, created_at)
        SELECT id, 'rp', 1000, 'start', '', strftime('%s', 'now') * 1000 FROM accounts;
",
    // O visual 0 é o campeão. Os campeões iniciais vêm do código e não ocupam linhas.
    "
    CREATE TABLE inventory (
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        champion TEXT NOT NULL, skin INTEGER NOT NULL, acquired_at INTEGER NOT NULL,
        PRIMARY KEY (account_id, champion, skin));
",
    // Um par de contas tem uma única linha, seja pedido ou amizade.
    "
    CREATE TABLE friendships (
        low INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        high INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        requested_by INTEGER NOT NULL, accepted_at INTEGER,
        PRIMARY KEY (low, high), CHECK (low < high));
    CREATE INDEX friendships_high ON friendships (high);
    CREATE TABLE messages (
        id INTEGER PRIMARY KEY,
        sender INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        recipient INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        text TEXT NOT NULL, sent_at INTEGER NOT NULL, read_at INTEGER);
    CREATE INDEX messages_pair ON messages (min(sender, recipient), max(sender, recipient), id);
    CREATE INDEX messages_unread ON messages (recipient, sender) WHERE read_at IS NULL;
",
    "
    CREATE TABLE rankings (
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        queue TEXT NOT NULL CHECK (queue IN ('rankedSolo', 'rankedFlex')),
        points INTEGER NOT NULL CHECK (points >= 0),
        wins INTEGER NOT NULL, losses INTEGER NOT NULL,
        PRIMARY KEY (account_id, queue));
",
    // Uma honra por conta e partida. Quem recebeu pode ser simulado ou ter excluído a conta.
    "
    CREATE TABLE honors (
        giver INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        match_id TEXT NOT NULL,
        receiver INTEGER REFERENCES accounts(id) ON DELETE SET NULL,
        kind TEXT NOT NULL CHECK (kind IN ('calm', 'teamwork', 'leadership')),
        created_at INTEGER NOT NULL,
        PRIMARY KEY (giver, match_id));
    CREATE INDEX honors_receiver ON honors (receiver, kind);
",
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Motion {
    System,
    Reduced,
    Full,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub motion: Motion,
    pub fullscreen: bool,
    pub social_open: bool,
    pub match_alert: bool,
    /// Fundo da Home: "campeão:visual", ou vazio para as cenas do Limiar.
    pub backdrop: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            motion: Motion::System,
            fullscreen: false,
            social_open: false,
            match_alert: true,
            backdrop: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wallet {
    pub ip: u64,
    pub rp: u64,
    /// Lançamentos mais recentes de IP e RP.
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub kind: String,
    pub amount: i64,
    pub reason: String,
    #[serde(rename = "ref")]
    pub reference: String,
    pub created_at: u64,
}

pub struct Storage {
    db: Mutex<Connection>,
    unsaved: bool,
}

impl Storage {
    /// Abre o banco. Um arquivo que não é um SQLite válido é preservado com outro nome.
    pub fn open(path: &Path) -> Result<Self> {
        match Self::init(Connection::open(path).map_err(AppError::storage)?) {
            Err(Failure::Corrupt) => {
                let backup = path.with_extension(format!("corrompido-{}", now_ms()));
                std::fs::rename(path, backup).map_err(AppError::storage)?;
                Self::init(Connection::open(path).map_err(AppError::storage)?)
            }
            other => other,
        }
        .map_err(|e| match e {
            Failure::Corrupt => AppError::storage("arquivo corrompido"),
            Failure::Other(e) => e,
        })
    }

    /// Sem o banco, o aplicativo ainda abre, em memória, e a interface avisa que nada será guardado.
    pub fn open_or_memory(path: &Path) -> Result<Self> {
        Self::open(path).or_else(|e| {
            eprintln!("banco local indisponível, usando memória: {e}");
            Ok(Self { unsaved: true, ..Self::in_memory()? })
        })
    }

    pub fn unsaved(&self) -> bool {
        self.unsaved
    }

    pub fn in_memory() -> Result<Self> {
        let db = Connection::open_in_memory().map_err(AppError::storage)?;
        Self::init(db).map_err(|_| AppError::storage("falha ao criar o banco em memória"))
    }

    fn init(mut db: Connection) -> std::result::Result<Self, Failure> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        let version: usize = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > MIGRATIONS.len() {
            return Err(Failure::Other(AppError::storage(
                "o banco foi criado por uma versão mais nova do aplicativo",
            )));
        }
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = db.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i + 1)?;
            tx.commit()?;
        }
        Ok(Self { db: Mutex::new(db), unsaved: false })
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Cria a conta. A primeira recebe o histórico e os ajustes que já existiam no banco.
    pub fn create_account(&self, name: &str, key: &str, password_hash: &str) -> Result<Account> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        let first: bool = tx
            .query_row("SELECT NOT EXISTS (SELECT 1 FROM accounts)", [], |r| r.get(0))
            .map_err(AppError::storage)?;
        tx.execute(
            "INSERT INTO accounts (name, name_key, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![name, key, password_hash, now_ms() as i64],
        )
        .map_err(|e| match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::ConstraintViolation) => AppError::invalid("Este nome já está em uso."),
            _ => AppError::storage(e),
        })?;
        let id = tx.last_insert_rowid();
        if first {
            for sql in [
                "INSERT INTO history SELECT ?1, id, played_at, json FROM matches",
                "INSERT INTO account_settings SELECT ?1, json FROM settings",
            ] {
                tx.execute(sql, [id]).map_err(AppError::storage)?;
            }
            tx.execute("DELETE FROM matches", []).map_err(AppError::storage)?;
        }
        post(&tx, id, "ip", START_IP as i64, "start", "")?;
        post(&tx, id, "rp", START_RP as i64, "start", "")?;
        tx.commit().map_err(AppError::storage)?;
        Ok(Account { id, name: name.into() })
    }

    /// Conta e hash da senha.
    pub fn account(&self, key: &str) -> Result<Option<(Account, String)>> {
        self.db()
            .query_row("SELECT id, name, password_hash FROM accounts WHERE name_key = ?1", [key], |r| {
                Ok((Account { id: r.get(0)?, name: r.get(1)? }, r.get(2)?))
            })
            .optional()
            .map_err(AppError::storage)
    }

    /// Apaga a conta e, em cascata, tudo o que é dela.
    pub fn delete_account(&self, id: AccountId) -> Result<()> {
        self.db().execute("DELETE FROM accounts WHERE id = ?1", [id]).map_err(AppError::storage)?;
        Ok(())
    }

    /// Ajustes da conta ou, sem ela, os do computador.
    pub fn settings(&self, account: Option<AccountId>) -> Result<Settings> {
        let db = self.db();
        let json: Option<String> = match account {
            Some(id) => {
                db.query_row("SELECT json FROM account_settings WHERE account_id = ?1", [id], |r| r.get(0))
            }
            None => db.query_row("SELECT json FROM settings WHERE id = 1", [], |r| r.get(0)),
        }
        .optional()
        .map_err(AppError::storage)?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub fn save_settings(&self, account: Option<AccountId>, settings: &Settings) -> Result<()> {
        let json = serde_json::to_string(settings).map_err(AppError::storage)?;
        let db = self.db();
        match account {
            Some(id) => db.execute(
                "INSERT OR REPLACE INTO account_settings (account_id, json) VALUES (?1, ?2)",
                params![id, json],
            ),
            None => db.execute("INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)", [json]),
        }
        .map_err(AppError::storage)?;
        Ok(())
    }

    /// Grava a partida para todas as contas dela, ou para nenhuma. Devolve os resultados na mesma ordem.
    pub fn finish_match(&self, entries: &[(AccountId, Mode, MatchResult)]) -> Result<Vec<MatchResult>> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        let saved = entries
            .iter()
            .map(|(account, mode, result)| finish_one(&tx, *account, *mode, result.clone()))
            .collect::<Result<_>>()?;
        tx.commit().map_err(AppError::storage)?;
        Ok(saved)
    }

    /// As duas filas ranqueadas, inclusive as que a conta ainda não jogou.
    pub fn rankings(&self, account: AccountId) -> Result<Vec<Ranking>> {
        let db = self.db();
        [Mode::RankedSolo, Mode::RankedFlex]
            .into_iter()
            .map(|mode| {
                let row = standing(&db, account, mode.ranked().unwrap_or_default())?;
                let (total, wins, losses) = row.unwrap_or_default();
                let (name, points) = tier(total);
                Ok(Ranking { queue: mode.label().into(), tier: row.map(|_| name), points, wins, losses })
            })
            .collect()
    }

    pub fn progress(&self, account: AccountId) -> Result<Progress> {
        balance(&self.db(), account, "xp").map(Progress::from_xp)
    }

    pub fn wallet(&self, account: AccountId) -> Result<Wallet> {
        let db = self.db();
        let mut query = db
            .prepare(
                "SELECT kind, amount, reason, ref, created_at FROM ledger
                 WHERE account_id = ?1 AND kind <> 'xp' ORDER BY id DESC LIMIT ?2",
            )
            .map_err(AppError::storage)?;
        let entries = query
            .query_map(params![account, STATEMENT_LIMIT], |r| {
                Ok(Entry {
                    kind: r.get(0)?,
                    amount: r.get(1)?,
                    reason: r.get(2)?,
                    reference: r.get(3)?,
                    created_at: r.get::<_, i64>(4)? as u64,
                })
            })
            .and_then(Iterator::collect)
            .map_err(AppError::storage)?;
        Ok(Wallet { ip: balance(&db, account, "ip")?, rp: balance(&db, account, "rp")?, entries })
    }

    pub fn contacts(&self, me: AccountId) -> Result<Vec<Contact>> {
        let db = self.db();
        let mut query = db
            .prepare(
                "SELECT a.id, a.name, f.requested_by, f.accepted_at IS NOT NULL,
                     (SELECT COUNT(*) FROM messages m
                      WHERE m.recipient = ?1 AND m.sender = a.id AND m.read_at IS NULL)
                 FROM friendships f JOIN accounts a ON a.id = CASE f.low WHEN ?1 THEN f.high ELSE f.low END
                 WHERE f.low = ?1 OR f.high = ?1 ORDER BY a.name_key",
            )
            .map_err(AppError::storage)?;
        query
            .query_map([me], |r| {
                Ok(Contact {
                    account: Account { id: r.get(0)?, name: r.get(1)? },
                    relation: relation_of(me, r.get(2)?, r.get(3)?),
                    unread: r.get(4)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(AppError::storage)
    }

    /// Repetir não cria outro pedido; pedir a quem já pediu aceita na hora.
    pub fn request_friend(&self, me: AccountId, other: AccountId) -> Result<()> {
        if me == other {
            return Err(AppError::invalid("Essa conta é a sua."));
        }
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        match relation(&tx, me, other)? {
            Some(Relation::Friend) => return Err(AppError::invalid("Vocês já são amigos.")),
            Some(Relation::Outgoing) => return Ok(()),
            Some(Relation::Incoming) => accept(&tx, me, other)?,
            None => {
                let pending: u32 = tx
                    .query_row(
                        "SELECT COUNT(*) FROM friendships
                         WHERE ?1 IN (low, high) AND requested_by = ?1 AND accepted_at IS NULL",
                        [me],
                        |r| r.get(0),
                    )
                    .map_err(AppError::storage)?;
                if pending >= REQUEST_LIMIT {
                    return Err(AppError::invalid("Você já tem 20 pedidos sem resposta."));
                }
                let (low, high) = pair(me, other);
                tx.execute(
                    "INSERT INTO friendships (low, high, requested_by) VALUES (?1, ?2, ?3)",
                    [low, high, me],
                )
                .map_err(AppError::storage)?;
            }
        }
        tx.commit().map_err(AppError::storage)
    }

    pub fn answer_friend(&self, me: AccountId, other: AccountId, yes: bool) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        if relation(&tx, me, other)? != Some(Relation::Incoming) {
            return Err(AppError::invalid("Este pedido não existe mais."));
        }
        if yes {
            accept(&tx, me, other)?;
        } else {
            let (low, high) = pair(me, other);
            tx.execute("DELETE FROM friendships WHERE low = ?1 AND high = ?2", [low, high])
                .map_err(AppError::storage)?;
        }
        tx.commit().map_err(AppError::storage)
    }

    /// Desfaz a amizade, ou o pedido enviado, e apaga a conversa dos dois lados.
    pub fn remove_friend(&self, me: AccountId, other: AccountId) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        let (low, high) = pair(me, other);
        tx.execute("DELETE FROM friendships WHERE low = ?1 AND high = ?2", [low, high])
            .map_err(AppError::storage)?;
        tx.execute(
            "DELETE FROM messages WHERE min(sender, recipient) = ?1 AND max(sender, recipient) = ?2",
            [low, high],
        )
        .map_err(AppError::storage)?;
        tx.commit().map_err(AppError::storage)
    }

    /// Grava a mensagem, como quem envia a vê. `read`: a outra pessoa está com a conversa aberta.
    pub fn send_message(&self, me: AccountId, other: AccountId, text: &str, read: bool) -> Result<Message> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        if relation(&tx, me, other)? != Some(Relation::Friend) {
            return Err(AppError::invalid("Só amigos podem conversar."));
        }
        let now = now_ms();
        tx.execute(
            "INSERT INTO messages (sender, recipient, text, sent_at, read_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![me, other, text, now as i64, read.then_some(now as i64)],
        )
        .map_err(AppError::storage)?;
        let id = tx.last_insert_rowid();
        let (low, high) = pair(me, other);
        tx.execute(
            "DELETE FROM messages WHERE min(sender, recipient) = ?1 AND max(sender, recipient) = ?2 AND id <=
             (SELECT id FROM messages WHERE min(sender, recipient) = ?1 AND max(sender, recipient) = ?2
              ORDER BY id DESC LIMIT 1 OFFSET ?3)",
            params![low, high, CHAT_CAPACITY as i64],
        )
        .map_err(AppError::storage)?;
        tx.commit().map_err(AppError::storage)?;
        Ok(Message {
            id: id as u64,
            friend_id: other.to_string(),
            mine: true,
            sender: None,
            text: text.into(),
            sent_at: now,
        })
    }

    /// Abre a conversa: devolve as mensagens e marca as recebidas como lidas.
    pub fn read_chat(&self, me: AccountId, other: AccountId) -> Result<Vec<Message>> {
        let db = self.db();
        if relation(&db, me, other)? != Some(Relation::Friend) {
            return Err(AppError::invalid("Só amigos podem conversar."));
        }
        db.execute(
            "UPDATE messages SET read_at = ?3 WHERE recipient = ?1 AND sender = ?2 AND read_at IS NULL",
            params![me, other, now_ms() as i64],
        )
        .map_err(AppError::storage)?;
        let (low, high) = pair(me, other);
        let mut query = db
            .prepare(
                "SELECT id, sender, text, sent_at FROM messages
                 WHERE min(sender, recipient) = ?1 AND max(sender, recipient) = ?2 ORDER BY id",
            )
            .map_err(AppError::storage)?;
        query
            .query_map([low, high], |r| {
                Ok(Message {
                    id: r.get::<_, i64>(0)? as u64,
                    friend_id: other.to_string(),
                    mine: r.get::<_, AccountId>(1)? == me,
                    sender: None,
                    text: r.get(2)?,
                    sent_at: r.get::<_, i64>(3)? as u64,
                })
            })
            .and_then(Iterator::collect)
            .map_err(AppError::storage)
    }

    /// Itens comprados e campeões iniciais.
    pub fn owned(&self, account: AccountId) -> Result<Owned> {
        owned(&self.db(), account)
    }

    /// Cobra e entrega na mesma transação. Comprar de novo o que já se tem não cobra.
    pub fn buy(
        &self,
        account: AccountId,
        champion: &str,
        skin: u32,
        currency: Currency,
        price: u32,
    ) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        let owned = owned(&tx, account)?;
        if owned.contains(&(champion.to_owned(), skin)) {
            return Ok(());
        }
        if skin != 0 && !owned.contains(&(champion.to_owned(), 0)) {
            return Err(AppError::invalid("Obtenha o campeão antes do visual."));
        }
        if balance(&tx, account, currency.key())? < u64::from(price) {
            return Err(AppError::invalid("Saldo insuficiente."));
        }
        post(&tx, account, currency.key(), -i64::from(price), "purchase", &format!("{champion}:{skin}"))?;
        tx.execute(
            "INSERT INTO inventory (account_id, champion, skin, acquired_at) VALUES (?1, ?2, ?3, ?4)",
            params![account, champion, skin, now_ms() as i64],
        )
        .map_err(AppError::storage)?;
        tx.commit().map_err(AppError::storage)
    }

    /// Grava a honra desta partida. Repetir devolve a que já existe.
    pub fn honor(
        &self,
        giver: AccountId,
        match_id: &str,
        honor: Honor,
        receiver: Option<AccountId>,
    ) -> Result<Honor> {
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        let json: Option<String> = tx
            .query_row(
                "SELECT json FROM history WHERE account_id = ?1 AND match_id = ?2",
                params![giver, match_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(AppError::storage)?;
        let json = json.ok_or_else(|| AppError::invalid("Esta partida não foi gravada."))?;
        let mut result: MatchResult = serde_json::from_str(&json).map_err(AppError::storage)?;
        if let Some(given) = result.honor {
            return Ok(given);
        }
        result.honor = Some(honor);
        let json = serde_json::to_string(&result).map_err(AppError::storage)?;
        tx.execute(
            "UPDATE history SET json = ?3 WHERE account_id = ?1 AND match_id = ?2",
            params![giver, match_id, json],
        )
        .map_err(AppError::storage)?;
        tx.execute(
            "INSERT INTO honors (giver, match_id, receiver, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![giver, match_id, receiver, honor.kind.key(), now_ms() as i64],
        )
        .map_err(AppError::storage)?;
        tx.commit().map_err(AppError::storage)?;
        Ok(honor)
    }

    pub fn honors(&self, account: AccountId) -> Result<Honors> {
        self.db()
            .query_row(
                "SELECT COUNT(*) FILTER (WHERE kind = 'calm'), COUNT(*) FILTER (WHERE kind = 'teamwork'),
                        COUNT(*) FILTER (WHERE kind = 'leadership')
                 FROM honors WHERE receiver = ?1",
                [account],
                |r| Ok(Honors { calm: r.get(0)?, teamwork: r.get(1)?, leadership: r.get(2)? }),
            )
            .map_err(AppError::storage)
    }

    pub fn history(&self, account: AccountId) -> Result<Vec<MatchResult>> {
        let db = self.db();
        let mut query = db
            .prepare("SELECT json FROM history WHERE account_id = ?1 ORDER BY played_at DESC, match_id DESC")
            .map_err(AppError::storage)?;
        let rows = query.query_map([account], |r| r.get::<_, String>(0)).map_err(AppError::storage)?;
        // Uma linha ilegível não pode esconder o resto do histórico.
        Ok(rows.flatten().filter_map(|json| serde_json::from_str(&json).ok()).collect())
    }
}

/// Experiência, IP, prêmios de nível, ranking e histórico de uma conta. Repetir devolve o que já foi gravado.
fn finish_one(
    tx: &Transaction<'_>,
    account: AccountId,
    mode: Mode,
    mut result: MatchResult,
) -> Result<MatchResult> {
    let known: Option<String> = tx
        .query_row(
            "SELECT json FROM history WHERE account_id = ?1 AND match_id = ?2",
            params![account, result.id],
            |r| r.get(0),
        )
        .optional()
        .map_err(AppError::storage)?;
    if let Some(json) = known {
        return serde_json::from_str(&json).map_err(AppError::storage);
    }
    let xp = balance(tx, account, "xp")?;
    let gain = reward(xp, result.win, mode.share());
    if !mode.recorded() {
        result.reward = Some(gain);
        return Ok(result);
    }
    pay(tx, account, xp, gain, &result.id)?;
    result.reward = Some(gain);
    if let Some(queue) = mode.ranked() {
        let (before, wins, losses) = standing(tx, account, queue)?.unwrap_or_default();
        let after = rank(before, result.win);
        tx.execute(
            "INSERT INTO rankings (account_id, queue, points, wins, losses) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT DO UPDATE SET points = ?3, wins = ?4, losses = ?5",
            params![account, queue, after, wins + u32::from(result.win), losses + u32::from(!result.win)],
        )
        .map_err(AppError::storage)?;
        let (tier, points) = tier(after);
        let change = i64::from(after) - i64::from(before);
        result.ranking = Some(RankChange { change, tier, points });
    }
    let json = serde_json::to_string(&result).map_err(AppError::storage)?;
    tx.execute(
        "INSERT INTO history (account_id, match_id, played_at, json) VALUES (?1, ?2, ?3, ?4)",
        params![account, result.id, result.played_at as i64, json],
    )
    .map_err(AppError::storage)?;
    tx.execute(
            "DELETE FROM history WHERE account_id = ?1 AND match_id NOT IN
             (SELECT match_id FROM history WHERE account_id = ?1 ORDER BY played_at DESC, match_id DESC LIMIT ?2)",
            params![account, HISTORY_LIMIT],
        )
        .map_err(AppError::storage)?;
    Ok(result)
}

/// Lança o que a partida rendeu a quem tinha `xp`, com um prêmio por nível alcançado.
fn pay(tx: &Transaction<'_>, account: AccountId, xp: u64, gain: Reward, match_id: &str) -> Result<()> {
    for (kind, amount) in [("xp", gain.xp), ("ip", gain.ip)] {
        if amount > 0 {
            post(tx, account, kind, amount as i64, "match", match_id)?;
        }
    }
    for level in Progress::from_xp(xp).level + 1..=gain.level_up.unwrap_or(0) {
        post(tx, account, "rp", RP_PER_LEVEL as i64, "level", &level.to_string())?;
    }
    Ok(())
}

/// Pontos, vitórias e derrotas em uma fila.
fn standing(db: &Connection, account: AccountId, queue: &str) -> Result<Option<(u32, u32, u32)>> {
    db.query_row(
        "SELECT points, wins, losses FROM rankings WHERE account_id = ?1 AND queue = ?2",
        params![account, queue],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .optional()
    .map_err(AppError::storage)
}

/// Amizade ou pedido, do ponto de vista de uma conta.
#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    pub account: Account,
    pub relation: Relation,
    pub unread: u32,
}

fn pair(a: AccountId, b: AccountId) -> (AccountId, AccountId) {
    (a.min(b), a.max(b))
}

/// `None` sem pedido nem amizade.
fn relation(db: &Connection, me: AccountId, other: AccountId) -> Result<Option<Relation>> {
    let (low, high) = pair(me, other);
    db.query_row(
        "SELECT requested_by, accepted_at IS NOT NULL FROM friendships WHERE low = ?1 AND high = ?2",
        [low, high],
        |r| Ok(relation_of(me, r.get(0)?, r.get(1)?)),
    )
    .optional()
    .map_err(AppError::storage)
}

fn relation_of(me: AccountId, requested_by: AccountId, accepted: bool) -> Relation {
    match (accepted, requested_by == me) {
        (true, _) => Relation::Friend,
        (false, true) => Relation::Outgoing,
        (false, false) => Relation::Incoming,
    }
}

fn accept(tx: &Transaction<'_>, me: AccountId, other: AccountId) -> Result<()> {
    for (id, full) in
        [(me, "Sua lista de amigos está cheia."), (other, "A lista de amigos dessa conta está cheia.")]
    {
        let friends: u32 = tx
            .query_row(
                "SELECT COUNT(*) FROM friendships WHERE ?1 IN (low, high) AND accepted_at IS NOT NULL",
                [id],
                |r| r.get(0),
            )
            .map_err(AppError::storage)?;
        if friends >= FRIEND_LIMIT {
            return Err(AppError::invalid(full));
        }
    }
    let (low, high) = pair(me, other);
    tx.execute(
        "UPDATE friendships SET accepted_at = ?3 WHERE low = ?1 AND high = ?2",
        params![low, high, now_ms() as i64],
    )
    .map_err(AppError::storage)?;
    Ok(())
}

/// Soma do extrato. Um saldo negativo seria um defeito: vira erro, nunca crédito.
fn balance(db: &Connection, account: AccountId, kind: &str) -> Result<u64> {
    let total: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM ledger WHERE account_id = ?1 AND kind = ?2",
            params![account, kind],
            |r| r.get(0),
        )
        .map_err(AppError::storage)?;
    u64::try_from(total).map_err(|_| AppError::storage("extrato negativo"))
}

fn owned(db: &Connection, account: AccountId) -> Result<Owned> {
    let mut query = db
        .prepare("SELECT champion, skin FROM inventory WHERE account_id = ?1")
        .map_err(AppError::storage)?;
    let mut owned: Owned = query
        .query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))
        .and_then(Iterator::collect)
        .map_err(AppError::storage)?;
    owned.extend(starters().map(|id| (id.to_owned(), 0)));
    Ok(owned)
}

/// Lança no extrato. O mesmo motivo com a mesma referência só entra uma vez.
fn post(
    tx: &Transaction<'_>,
    account: AccountId,
    kind: &str,
    amount: i64,
    reason: &str,
    reference: &str,
) -> Result<()> {
    tx.execute(
        "INSERT INTO ledger (account_id, kind, amount, reason, ref, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![account, kind, amount, reason, reference, now_ms() as i64],
    )
    .map_err(AppError::storage)?;
    Ok(())
}

/// Trava de instância, ao lado do banco. Vale enquanto o arquivo devolvido existir, mesmo que o processo caia.
pub fn lock(database: &Path) -> Result<File> {
    let file = File::create(database.with_extension("lock")).map_err(AppError::storage)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(AppError::unavailable("O Limiar já está aberto.")),
        Err(TryLockError::Error(e)) => Err(AppError::storage(e)),
    }
}

enum Failure {
    Corrupt,
    Other(AppError),
}

impl From<rusqlite::Error> for Failure {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        match error.sqlite_error_code() {
            Some(DatabaseCorrupt | NotADatabase) => Self::Corrupt,
            _ => Self::Other(AppError::storage(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::HonorKind;

    fn result(n: u32) -> MatchResult {
        MatchResult {
            id: format!("m{n}"),
            played_at: n.into(),
            duration_secs: 1,
            mode: "x".into(),
            win: true,
            players: vec![],
            reward: None,
            ranking: None,
            seed: None,
            honor: None,
        }
    }

    fn finish(s: &Storage, account: AccountId, result: MatchResult) -> Result<MatchResult> {
        s.finish_match(&[(account, Mode::RankedSolo, result)]).map(|mut saved| saved.remove(0))
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("limiar-{name}-{}-{}", std::process::id(), now_ms()));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn history_is_deduplicated_and_limited_per_account() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        let bia = s.create_account("Bia", "bia", "h").unwrap().id;
        finish(&s, bia, result(1)).unwrap();
        for n in 0..HISTORY_LIMIT + 5 {
            finish(&s, ana, result(n)).unwrap();
        }
        finish(&s, ana, result(HISTORY_LIMIT + 4)).unwrap();
        let history = s.history(ana).unwrap();
        assert_eq!(history.len(), HISTORY_LIMIT as usize);
        assert_eq!(history[0].id, format!("m{}", HISTORY_LIMIT + 4));
        assert_eq!(s.history(bia).unwrap()[0].id, "m1", "o limite de uma conta não apaga a outra");
    }

    #[test]
    fn data_survives_reopen_and_corrupt_file_is_preserved() {
        let dir = temp_dir("banco");
        let path = dir.join("limiar.db");
        let settings = Settings { fullscreen: true, ..Settings::default() };
        Storage::open(&path).unwrap().save_settings(None, &settings).unwrap();
        assert_eq!(Storage::open(&path).unwrap().settings(None).unwrap(), settings);

        std::fs::write(&path, "isto não é um banco".repeat(100)).unwrap();
        assert_eq!(Storage::open(&path).unwrap().settings(None).unwrap(), Settings::default());
        let kept = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|f| f.file_name().to_string_lossy().contains("corrompido"));
        assert!(kept);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn several_levels_at_once_pay_each_level() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        {
            let mut db = s.db();
            let tx = db.transaction().unwrap();
            pay(&tx, ana, 0, reward(0, true, 500), "m1").unwrap();
            tx.commit().unwrap();
        }
        let wallet = s.wallet(ana).unwrap();
        let levels: Vec<_> =
            wallet.entries.iter().filter(|e| e.reason == "level").map(|e| e.reference.as_str()).collect();
        assert_eq!((levels, wallet.rp), (vec!["4", "3", "2"], START_RP + 3 * RP_PER_LEVEL));
        assert_eq!(s.progress(ana).unwrap().level, 4);
    }

    #[test]
    fn honor_needs_a_saved_match_and_survives_upgrade_and_reopen() {
        let dir = temp_dir("honra");
        let path = dir.join("limiar.db");
        {
            // Banco da versão anterior, com uma partida gravada.
            let old = Connection::open(&path).unwrap();
            MIGRATIONS[..6].iter().for_each(|sql| old.execute_batch(sql).unwrap());
            old.pragma_update(None, "user_version", 6).unwrap();
            old.execute(
                "INSERT INTO accounts VALUES (1, 'Ana', 'ana', 'h', 0), (2, 'Bia', 'bia', 'h', 0)",
                [],
            )
            .unwrap();
            let mut json = serde_json::to_value(result(1)).unwrap();
            json.as_object_mut().unwrap().remove("honor");
            old.execute("INSERT INTO history VALUES (1, 'm1', 1, ?1)", [json.to_string()]).unwrap();
        }
        let honor = |kind| Honor { player: 1, kind };
        let s = Storage::open(&path).unwrap();
        assert!(s.honor(1, "m2", honor(HonorKind::Calm), Some(2)).is_err(), "partida não gravada");
        s.honor(1, "m1", honor(HonorKind::Calm), Some(2)).unwrap();
        let again = s.honor(1, "m1", honor(HonorKind::Leadership), Some(2)).unwrap();
        assert_eq!(again.kind, HonorKind::Calm, "repetir devolve a primeira");
        drop(s);
        let s = Storage::open(&path).unwrap();
        assert_eq!(s.honors(2).unwrap(), Honors { calm: 1, teamwork: 0, leadership: 0 });
        s.delete_account(2).unwrap();
        assert_eq!(s.history(1).unwrap()[0].honor, Some(honor(HonorKind::Calm)));
        drop(s);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn first_account_inherits_a_v02_database_and_the_second_starts_empty() {
        let dir = temp_dir("v02");
        let path = dir.join("limiar.db");
        let settings = Settings { backdrop: "Ahri:1".into(), ..Settings::default() };
        {
            // Banco como a v0.2 o deixava: só a primeira migração.
            let old = Connection::open(&path).unwrap();
            old.execute_batch(MIGRATIONS[0]).unwrap();
            old.pragma_update(None, "user_version", 1).unwrap();
            let json = serde_json::to_string(&settings).unwrap();
            old.execute("INSERT INTO settings (id, json) VALUES (1, ?1)", [json]).unwrap();
            for n in 1..=2 {
                let json = serde_json::to_string(&result(n)).unwrap();
                old.execute("INSERT INTO matches VALUES (?1, ?2, ?3)", params![format!("m{n}"), n, json])
                    .unwrap();
            }
        }
        let s = Storage::open(&path).unwrap();
        assert_eq!(s.settings(None).unwrap(), settings);
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        assert_eq!(s.history(ana).unwrap(), [result(2), result(1)]);
        assert_eq!(s.settings(Some(ana)).unwrap(), settings);
        let bia = s.create_account("Bia", "bia", "h").unwrap().id;
        assert_eq!(s.history(bia).unwrap(), []);
        assert_eq!(s.settings(Some(bia)).unwrap(), Settings::default());
        drop(s);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn deleting_an_account_leaves_no_rows_behind() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        let bia = s.create_account("Bia", "bia", "h").unwrap().id;
        for id in [ana, bia] {
            finish(&s, id, result(1)).unwrap();
            s.save_settings(Some(id), &Settings::default()).unwrap();
            s.buy(id, "Ahri", 1, Currency::Rp, 800).unwrap();
        }
        s.delete_account(ana).unwrap();
        // Toda tabela com dono entra na conta, inclusive as que forem criadas depois.
        let db = s.db();
        let owned: Vec<String> = db
            .prepare(
                "SELECT m.name FROM sqlite_schema m JOIN pragma_table_info(m.name) c
                 WHERE m.type = 'table' AND c.name = 'account_id'",
            )
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(owned.len(), 5);
        let count = |sql: String, id: AccountId| db.query_row(&sql, [id], |r| r.get::<_, u32>(0)).unwrap();
        for table in owned {
            let sql = format!("SELECT COUNT(*) FROM {table} WHERE account_id = ?1");
            assert!(count(sql.clone(), ana) == 0 && count(sql, bia) > 0, "{table}");
        }
        assert_eq!(count("SELECT COUNT(*) FROM accounts WHERE id = ?1".into(), ana), 0);
    }

    fn totals(s: &Storage, id: AccountId) -> (u64, u64, Progress) {
        let w = s.wallet(id).unwrap();
        (w.ip, w.rp, s.progress(id).unwrap())
    }

    #[test]
    fn a_match_pays_once() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        assert_eq!(totals(&s, ana), (1500, 1000, Progress::from_xp(0)));
        let paid = finish(&s, ana, result(1)).unwrap();
        assert_eq!(paid.reward.unwrap().level_up, Some(2));
        assert_eq!(totals(&s, ana), (1750, 1100, Progress::from_xp(200)));
        assert_eq!(finish(&s, ana, result(1)).unwrap(), paid);
        assert_eq!(totals(&s, ana), (1750, 1100, Progress::from_xp(200)));
    }

    #[test]
    fn ranking_counts_each_ranked_match_once() {
        let s = Storage::in_memory().unwrap();
        let [ana, bia] = ["ana", "bia"].map(|n| s.create_account(n, n, "h").unwrap().id);
        let of = |id| {
            let queues = s.rankings(id).unwrap();
            let solo = &queues[0];
            assert!(queues[1].tier.is_none(), "a flexível é separada");
            (solo.tier.clone(), solo.points, solo.wins, solo.losses)
        };
        assert_eq!(of(ana), (None, 0, 0, 0));
        s.finish_match(&[(ana, Mode::Draft, result(1)), (bia, Mode::Aram, result(1))]).unwrap();
        assert_eq!(of(ana), (None, 0, 0, 0), "modo sem pontos");
        let lost = MatchResult { win: false, ..result(2) };
        let entries = [(ana, Mode::RankedSolo, result(2)), (bia, Mode::RankedSolo, lost)];
        let saved = s.finish_match(&entries).unwrap();
        assert_eq!(saved[0].ranking.as_ref().map(|r| (r.change, r.points)), Some((20, 20)));
        assert_eq!(saved[1].ranking.as_ref().map(|r| (r.change, r.points)), Some((0, 0)));
        assert_eq!(s.finish_match(&entries).unwrap(), saved);
        let bronze = || Some("Bronze IV".to_owned());
        assert_eq!((of(ana), of(bia)), ((bronze(), 20, 1, 0), (bronze(), 0, 0, 1)));
        // Uma conta que falha impede a gravação de todas.
        let wallet = s.wallet(ana).unwrap().ip;
        assert!(
            s.finish_match(&[(ana, Mode::RankedSolo, result(3)), (999, Mode::RankedSolo, result(3))])
                .is_err()
        );
        assert_eq!((of(ana), s.wallet(ana).unwrap().ip), ((bronze(), 20, 1, 0), wallet));
    }

    #[test]
    fn a_failed_write_leaves_nothing_behind() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        let before = totals(&s, ana);
        // A última gravação de cada operação falha.
        s.db()
            .execute_batch(
                "CREATE TRIGGER h BEFORE INSERT ON history BEGIN SELECT RAISE(ABORT, 'falha'); END;
                 CREATE TRIGGER i BEFORE INSERT ON inventory BEGIN SELECT RAISE(ABORT, 'falha'); END;",
            )
            .unwrap();
        assert!(finish(&s, ana, result(1)).is_err());
        assert!(s.buy(ana, "Teemo", 0, Currency::Ip, 1500).is_err());
        assert_eq!(totals(&s, ana), before);
        assert!(s.history(ana).unwrap().is_empty());
    }

    #[test]
    fn buying_charges_once_and_refusals_change_nothing() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        let bia = s.create_account("Bia", "bia", "h").unwrap().id;
        assert!(s.buy(ana, "Teemo", 1, Currency::Rp, 400).is_err(), "visual exige o campeão");
        assert!(s.buy(ana, "Teemo", 0, Currency::Ip, 1501).is_err(), "sem saldo");
        s.buy(ana, "Ahri", 0, Currency::Ip, 1500).expect("campeão inicial não é cobrado");
        assert_eq!(s.wallet(ana).unwrap().ip, 1500);
        s.buy(ana, "Teemo", 0, Currency::Ip, 1500).unwrap();
        s.buy(ana, "Teemo", 0, Currency::Rp, 300).expect("clique duplo é inofensivo");
        s.buy(ana, "Teemo", 1, Currency::Rp, 400).unwrap();
        let wallet = s.wallet(ana).unwrap();
        assert_eq!((wallet.ip, wallet.rp, wallet.entries.len()), (0, 600, 4));
        assert_eq!((wallet.entries[0].amount, &*wallet.entries[0].reference), (-400, "Teemo:1"));
        assert_eq!(s.owned(ana).unwrap().len(), 22);
        assert_eq!((s.owned(bia).unwrap().len(), s.wallet(bia).unwrap().ip), (20, 1500));
    }

    #[test]
    fn accounts_from_before_the_wallet_get_the_starting_balance() {
        let db = Connection::open_in_memory().unwrap();
        for sql in &MIGRATIONS[..2] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 2).unwrap();
        db.execute("INSERT INTO accounts VALUES (1, 'Ana', 'ana', 'h', 0)", []).unwrap();
        let Ok(s) = Storage::init(db) else { panic!("a migração falhou") };
        assert_eq!(totals(&s, 1), (START_IP, START_RP, Progress::from_xp(0)));
    }

    #[test]
    fn friendships_and_messages_belong_to_the_pair() {
        let s = Storage::in_memory().unwrap();
        let [ana, bia, caio] =
            ["Ana", "Bia", "Caio"].map(|n| s.create_account(n, &n.to_lowercase(), "h").unwrap().id);
        let relations =
            |id| s.contacts(id).unwrap().into_iter().map(|c| (c.account.id, c.relation)).collect::<Vec<_>>();
        assert!(s.request_friend(ana, ana).is_err());
        s.request_friend(ana, bia).unwrap();
        s.request_friend(ana, bia).expect("repetir é inofensivo");
        assert_eq!(relations(ana), [(bia, Relation::Outgoing)]);
        assert_eq!(relations(bia), [(ana, Relation::Incoming)]);
        assert!(s.answer_friend(ana, bia, true).is_err(), "quem pediu não aceita por quem recebeu");
        assert!(s.send_message(ana, bia, "oi", false).is_err(), "pedido ainda não é amizade");
        // Pedidos cruzados viram uma única amizade.
        s.request_friend(bia, ana).unwrap();
        assert_eq!(
            (relations(ana), relations(bia)),
            (vec![(bia, Relation::Friend)], vec![(ana, Relation::Friend)])
        );
        s.request_friend(caio, ana).unwrap();
        s.answer_friend(ana, caio, true).unwrap();

        s.send_message(caio, ana, "de outra conversa", false).unwrap();
        for n in 0..=CHAT_CAPACITY {
            s.send_message(ana, bia, &n.to_string(), false).unwrap();
        }
        assert_eq!(s.contacts(bia).unwrap()[0].unread, CHAT_CAPACITY as u32);
        let chat = s.read_chat(bia, ana).unwrap();
        assert_eq!((chat.len(), &*chat[0].text, chat[0].mine), (CHAT_CAPACITY, "1", false));
        assert_eq!(s.contacts(bia).unwrap()[0].unread, 0);
        assert!(s.read_chat(bia, caio).is_err());

        s.remove_friend(bia, ana).unwrap();
        assert_eq!((relations(ana), relations(bia)), (vec![(caio, Relation::Friend)], vec![]));
        assert_eq!(s.read_chat(ana, caio).unwrap().len(), 1, "a outra conversa continua");
        s.delete_account(caio).unwrap();
        let left = |table| {
            s.db().query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get::<_, u32>(0)).unwrap()
        };
        assert_eq!((left("friendships"), left("messages")), (0, 0));
    }

    #[test]
    fn friend_and_request_limits() {
        let s = Storage::in_memory().unwrap();
        let ana = s.create_account("Ana", "ana", "h").unwrap().id;
        let others: Vec<_> =
            (0..=FRIEND_LIMIT).map(|n| s.create_account("x", &format!("x{n}"), "h").unwrap().id).collect();
        for id in &others[..REQUEST_LIMIT as usize] {
            s.request_friend(ana, *id).unwrap();
        }
        assert!(s.request_friend(ana, others[REQUEST_LIMIT as usize]).is_err());
        for id in &others[..FRIEND_LIMIT as usize] {
            s.request_friend(*id, ana).unwrap();
            if s.contacts(*id).unwrap()[0].relation != Relation::Friend {
                s.answer_friend(ana, *id, true).unwrap();
            }
        }
        let last = others[FRIEND_LIMIT as usize];
        s.request_friend(last, ana).unwrap();
        assert!(s.answer_friend(ana, last, true).unwrap_err().message.contains("cheia"));
    }

    #[test]
    fn second_instance_is_refused_until_the_first_ends() {
        let dir = temp_dir("trava");
        let path = dir.join("limiar.db");
        let first = lock(&path).unwrap();
        assert_eq!(lock(&path).unwrap_err().message, "O Limiar já está aberto.");
        drop(first);
        lock(&path).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
