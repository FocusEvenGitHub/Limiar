//! SQLite local: contas, ajustes e histórico. Da senha, só o hash. Nunca guarda chat.
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, TryLockError},
    path::Path,
    sync::{Mutex, MutexGuard},
};

use crate::{
    account::{Account, AccountId},
    core::{AppError, MatchResult, Result, now_ms},
};

pub const HISTORY_LIMIT: u32 = 200;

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
    /// Arte de fundo da Home, como "campeão:visual".
    pub backdrop: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            motion: Motion::System,
            fullscreen: false,
            social_open: false,
            match_alert: true,
            backdrop: "Kindred:0".into(),
        }
    }
}

pub struct Storage(Mutex<Connection>);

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
        Ok(Self(Mutex::new(db)))
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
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

    /// Repetir o mesmo resultado não duplica a partida.
    pub fn save_match(&self, account: AccountId, result: &MatchResult) -> Result<()> {
        let json = serde_json::to_string(result).map_err(AppError::storage)?;
        let mut db = self.db();
        let tx = db.transaction().map_err(AppError::storage)?;
        tx.execute(
            "INSERT OR IGNORE INTO history (account_id, match_id, played_at, json) VALUES (?1, ?2, ?3, ?4)",
            params![account, result.id, result.played_at as i64, json],
        )
        .map_err(AppError::storage)?;
        tx.execute(
            "DELETE FROM history WHERE account_id = ?1 AND match_id NOT IN
             (SELECT match_id FROM history WHERE account_id = ?1 ORDER BY played_at DESC, match_id DESC LIMIT ?2)",
            params![account, HISTORY_LIMIT],
        )
        .map_err(AppError::storage)?;
        tx.commit().map_err(AppError::storage)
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

    fn result(n: u32) -> MatchResult {
        MatchResult {
            id: format!("m{n}"),
            played_at: n.into(),
            duration_secs: 1,
            mode: "x".into(),
            win: true,
            players: vec![],
        }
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
        s.save_match(bia, &result(1)).unwrap();
        for n in 0..HISTORY_LIMIT + 5 {
            s.save_match(ana, &result(n)).unwrap();
        }
        s.save_match(ana, &result(HISTORY_LIMIT + 4)).unwrap();
        let history = s.history(ana).unwrap();
        assert_eq!(history.len(), HISTORY_LIMIT as usize);
        assert_eq!(history[0].id, format!("m{}", HISTORY_LIMIT + 4));
        assert_eq!(s.history(bia).unwrap(), [result(1)], "o limite de uma conta não apaga a outra");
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
            s.save_match(id, &result(1)).unwrap();
            s.save_settings(Some(id), &Settings::default()).unwrap();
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
        assert_eq!(owned.len(), 2);
        let count = |sql: String, id: AccountId| db.query_row(&sql, [id], |r| r.get::<_, u32>(0)).unwrap();
        for table in owned {
            let sql = format!("SELECT COUNT(*) FROM {table} WHERE account_id = ?1");
            assert_eq!((count(sql.clone(), ana), count(sql, bia)), (0, 1), "{table}");
        }
        assert_eq!(count("SELECT COUNT(*) FROM accounts WHERE id = ?1".into(), ana), 0);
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
