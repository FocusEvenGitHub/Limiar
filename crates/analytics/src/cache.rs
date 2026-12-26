//! Cache em SQLite, em arquivo próprio. Tudo que é de um perfil some com ele.
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use crate::{Result, game::Game};

pub const DAY: u64 = 24 * 3_600_000;
/// Perfil sem consulta por este tempo é apagado.
const KEEP: u64 = 30 * DAY;

/// Cada item é uma versão do schema. Só acrescente ao fim.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE profiles (
        id INTEGER PRIMARY KEY, server TEXT NOT NULL, puuid TEXT NOT NULL,
        name TEXT NOT NULL, tag TEXT NOT NULL, key TEXT NOT NULL,
        resolved_at INTEGER NOT NULL, seen_at INTEGER NOT NULL,
        UNIQUE (server, puuid), UNIQUE (server, key));
    CREATE TABLE documents (
        profile INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
        kind TEXT NOT NULL, fetched_at INTEGER NOT NULL, json TEXT NOT NULL,
        PRIMARY KEY (profile, kind));
    CREATE TABLE games (
        profile INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
        id TEXT NOT NULL, json TEXT, timeline TEXT,
        PRIMARY KEY (profile, id));
    CREATE TABLE rank_days (
        profile INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
        day INTEGER NOT NULL, json TEXT NOT NULL,
        PRIMARY KEY (profile, day));
"];

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub id: i64,
    pub puuid: String,
    pub name: String,
    pub tag: String,
    pub resolved_at: u64,
}

pub struct Cache(Mutex<Connection>);

impl Cache {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path)?)
    }
    pub fn in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut db: Connection) -> Result<Self> {
        db.pragma_update(None, "foreign_keys", true)?;
        // Apagar um perfil apaga também o conteúdo das páginas do arquivo.
        db.pragma_update(None, "secure_delete", true)?;
        let version: usize = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = db.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
            tx.commit()?;
        }
        Ok(Self(Mutex::new(db)))
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn purge(&self, now: u64) -> Result<()> {
        self.db().execute("DELETE FROM profiles WHERE seen_at < ?1", [now.saturating_sub(KEEP)])?;
        Ok(())
    }

    pub fn find(&self, server: &str, key: &str) -> Result<Option<Profile>> {
        let read = |r: &rusqlite::Row| {
            Ok(Profile {
                id: r.get(0)?,
                puuid: r.get(1)?,
                name: r.get(2)?,
                tag: r.get(3)?,
                resolved_at: r.get(4)?,
            })
        };
        let sql = "SELECT id, puuid, name, tag, resolved_at FROM profiles WHERE server = ?1 AND key = ?2";
        Ok(self.db().query_row(sql, [server, key], read).optional()?)
    }

    pub fn seen(&self, profile: i64, now: u64) -> Result<()> {
        self.db().execute("UPDATE profiles SET seen_at = ?2 WHERE id = ?1", params![profile, now])?;
        Ok(())
    }

    /// Grava a conta deste Riot ID. Quem o usava antes perde o registro: o nome mudou de dono.
    pub fn resolve(
        &self,
        server: &str,
        key: &str,
        (puuid, name, tag): (&str, &str, &str),
        now: u64,
    ) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        tx.execute(
            "DELETE FROM profiles WHERE server = ?1 AND key = ?2 AND puuid <> ?3",
            [server, key, puuid],
        )?;
        tx.execute(
            "INSERT INTO profiles (server, puuid, name, tag, key, resolved_at, seen_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT (server, puuid) DO UPDATE SET name = ?3, tag = ?4, key = ?5, resolved_at = ?6, seen_at = ?6",
            params![server, puuid, name, tag, key, now],
        )?;
        Ok(tx.commit()?)
    }

    pub fn forget(&self, server: &str, key: &str) -> Result<bool> {
        Ok(self.db().execute("DELETE FROM profiles WHERE server = ?1 AND key = ?2", [server, key])? > 0)
    }

    pub fn document(&self, profile: i64, kind: &str) -> Result<Option<(u64, Value)>> {
        let sql = "SELECT fetched_at, json FROM documents WHERE profile = ?1 AND kind = ?2";
        let row: Option<(u64, String)> =
            self.db().query_row(sql, params![profile, kind], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        row.map(|(at, json)| Ok((at, serde_json::from_str(&json)?))).transpose()
    }

    pub fn save_document(&self, profile: i64, kind: &str, now: u64, value: &Value) -> Result<()> {
        let sql =
            "INSERT OR REPLACE INTO documents (profile, kind, fetched_at, json) VALUES (?1, ?2, ?3, ?4)";
        self.db().execute(sql, params![profile, kind, now, value.to_string()])?;
        Ok(())
    }

    /// Um registro por dia: o último do dia vale.
    pub fn save_ranks(&self, profile: i64, now: u64, ranks: &Value) -> Result<()> {
        let sql = "INSERT OR REPLACE INTO rank_days (profile, day, json) VALUES (?1, ?2, ?3)";
        self.db().execute(sql, params![profile, now / DAY * DAY, ranks.to_string()])?;
        Ok(())
    }

    pub fn ranks(&self, profile: i64) -> Result<Vec<(u64, Value)>> {
        let db = self.db();
        let mut query = db.prepare("SELECT day, json FROM rank_days WHERE profile = ?1 ORDER BY day")?;
        let rows = query.query_map([profile], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (day, json) = row?;
            Ok((day, serde_json::from_str(&json)?))
        })
        .collect()
    }

    /// `None`: nunca consultada. `Some(None)`: consultada, mas não pode aparecer.
    pub fn game(&self, profile: i64, id: &str) -> Result<Option<Option<Game>>> {
        let json: Option<Option<String>> = self
            .db()
            .query_row("SELECT json FROM games WHERE profile = ?1 AND id = ?2", params![profile, id], |r| {
                r.get(0)
            })
            .optional()?;
        json.map(|json| json.map(|j| Ok(serde_json::from_str(&j)?)).transpose()).transpose()
    }

    pub fn save_game(&self, profile: i64, id: &str, game: Option<&Game>) -> Result<()> {
        let json = game.map(serde_json::to_string).transpose()?;
        let sql = "INSERT OR REPLACE INTO games (profile, id, json) VALUES (?1, ?2, ?3)";
        self.db().execute(sql, params![profile, id, json])?;
        Ok(())
    }

    pub fn timeline<T: DeserializeOwned>(&self, profile: i64, id: &str) -> Result<Option<T>> {
        let sql = "SELECT timeline FROM games WHERE profile = ?1 AND id = ?2";
        let json: Option<String> =
            self.db().query_row(sql, params![profile, id], |r| r.get(0)).optional()?.flatten();
        Ok(json.map(|j| serde_json::from_str(&j)).transpose()?)
    }

    pub fn save_timeline(&self, profile: i64, id: &str, timeline: &impl Serialize) -> Result<()> {
        let json = serde_json::to_string(timeline)?;
        self.db().execute(
            "UPDATE games SET timeline = ?3 WHERE profile = ?1 AND id = ?2",
            params![profile, id, json],
        )?;
        Ok(())
    }

    /// Linhas em todas as tabelas, para os testes.
    pub fn rows(&self) -> Result<u32> {
        let sql = "SELECT (SELECT count(*) FROM profiles) + (SELECT count(*) FROM documents)
                 + (SELECT count(*) FROM games) + (SELECT count(*) FROM rank_days)";
        Ok(self.db().query_row(sql, [], |r| r.get(0))?)
    }
}
