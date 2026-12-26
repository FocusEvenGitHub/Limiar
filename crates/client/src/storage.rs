//! SQLite local: configurações e histórico. Nunca guarda tokens, credenciais ou chat.
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use crate::core::{AppError, MatchResult, Result, now_ms};

pub const HISTORY_LIMIT: u32 = 200;

/// Cada item é uma versão do schema. Só acrescente ao fim.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);
    CREATE TABLE matches (id TEXT PRIMARY KEY, played_at INTEGER NOT NULL, json TEXT NOT NULL);
    CREATE INDEX matches_played_at ON matches (played_at DESC);
"];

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

    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> = self
            .db()
            .query_row("SELECT json FROM settings WHERE id = 1", [], |r| r.get(0))
            .optional()
            .map_err(AppError::storage)?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        let json = serde_json::to_string(settings).map_err(AppError::storage)?;
        self.db()
            .execute("INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)", [json])
            .map_err(AppError::storage)?;
        Ok(())
    }

    /// Repetir o mesmo resultado (por exemplo, após uma reconexão) não duplica a partida.
    pub fn save_match(&self, result: &MatchResult) -> Result<()> {
        let json = serde_json::to_string(result).map_err(AppError::storage)?;
        let db = self.db();
        db.execute(
            "INSERT OR IGNORE INTO matches (id, played_at, json) VALUES (?1, ?2, ?3)",
            params![result.id, result.played_at as i64, json],
        )
        .map_err(AppError::storage)?;
        db.execute(
            "DELETE FROM matches WHERE id NOT IN
             (SELECT id FROM matches ORDER BY played_at DESC, id DESC LIMIT ?1)",
            [HISTORY_LIMIT],
        )
        .map_err(AppError::storage)?;
        Ok(())
    }

    pub fn history(&self) -> Result<Vec<MatchResult>> {
        let db = self.db();
        let mut query = db
            .prepare("SELECT json FROM matches ORDER BY played_at DESC, id DESC")
            .map_err(AppError::storage)?;
        let rows = query.query_map([], |r| r.get::<_, String>(0)).map_err(AppError::storage)?;
        // Uma linha ilegível não pode esconder o resto do histórico.
        Ok(rows.flatten().filter_map(|json| serde_json::from_str(&json).ok()).collect())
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

    #[test]
    fn history_is_deduplicated_and_limited() {
        let s = Storage::in_memory().unwrap();
        for n in 0..HISTORY_LIMIT + 5 {
            s.save_match(&result(n)).unwrap();
        }
        s.save_match(&result(HISTORY_LIMIT + 4)).unwrap();
        let history = s.history().unwrap();
        assert_eq!(history.len(), HISTORY_LIMIT as usize);
        assert_eq!(history[0].id, format!("m{}", HISTORY_LIMIT + 4));
    }

    #[test]
    fn data_survives_reopen_and_corrupt_file_is_preserved() {
        let dir = std::env::temp_dir().join(format!("limiar-{}-{}", std::process::id(), now_ms()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("limiar.db");
        let settings = Settings { fullscreen: true, ..Settings::default() };
        Storage::open(&path).unwrap().save_settings(&settings).unwrap();
        assert_eq!(Storage::open(&path).unwrap().settings().unwrap(), settings);

        std::fs::write(&path, "isto não é um banco".repeat(100)).unwrap();
        assert_eq!(Storage::open(&path).unwrap().settings().unwrap(), Settings::default());
        let kept = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|f| f.file_name().to_string_lossy().contains("corrompido"));
        assert!(kept);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
