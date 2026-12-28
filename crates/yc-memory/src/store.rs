use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use quipu_embed::{CounterRow, CountsQuery, Record, Store, StoreError};
use rusqlite::{Connection, OptionalExtension, params};

/// One connection for all threads, without a write-ahead log: removed texts would stay in it.
pub struct SqliteStore {
    connection: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let connection = Connection::open(path)?;
        connection.execute_batch(
            "PRAGMA secure_delete = ON;
             PRAGMA busy_timeout = 1000;
             CREATE TABLE IF NOT EXISTS memory (
                 user TEXT PRIMARY KEY, data TEXT NOT NULL, rev INTEGER NOT NULL, purge_at INTEGER);
             CREATE INDEX IF NOT EXISTS memory_due ON memory (purge_at) WHERE purge_at IS NOT NULL;
             CREATE TABLE IF NOT EXISTS memory_count (
                 user TEXT, day TEXT, name TEXT, value INTEGER NOT NULL,
                 PRIMARY KEY (user, day, name));",
        )?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Store for SqliteStore {
    fn load(&self, user: &str) -> Result<Option<Record>, StoreError> {
        let record = self
            .connection()
            .query_row(
                "SELECT data, rev FROM memory WHERE user = ?1",
                [user],
                |row| {
                    Ok(Record {
                        data: row.get(0)?,
                        rev: row.get(1)?,
                    })
                },
            )
            .optional()?;
        Ok(record)
    }

    fn save(
        &self,
        user: &str,
        data: &str,
        rev: Option<i64>,
        purge_at: Option<u64>,
    ) -> Result<bool, StoreError> {
        let purge_at = purge_at.map(i64::try_from).transpose()?;
        let connection = self.connection();
        let written = match rev {
            None => connection.execute(
                "INSERT INTO memory VALUES (?1, ?2, random(), ?3) ON CONFLICT DO NOTHING",
                params![user, data, purge_at],
            )?,
            Some(rev) => connection.execute(
                "UPDATE memory SET data = ?2, rev = random(), purge_at = ?3
                 WHERE user = ?1 AND rev = ?4",
                params![user, data, purge_at, rev],
            )?,
        };
        Ok(written == 1)
    }

    fn due(&self, now: u64, limit: usize) -> Result<Vec<String>, StoreError> {
        let connection = self.connection();
        let mut query = connection
            .prepare("SELECT user FROM memory WHERE purge_at <= ?1 ORDER BY purge_at LIMIT ?2")?;
        let limits = params![i64::try_from(now)?, i64::try_from(limit)?];
        let users = query.query_map(limits, |row| row.get(0))?;
        Ok(users.collect::<rusqlite::Result<_>>()?)
    }

    fn count(&self, user: &str, day: &str, counters: &[(String, u64)]) -> Result<(), StoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for (name, value) in counters {
            transaction.execute(
                "INSERT INTO memory_count VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT DO UPDATE SET value = value + excluded.value",
                params![user, day, name, i64::try_from(*value)?],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn counts(&self, query: &CountsQuery) -> Result<Vec<CounterRow>, StoreError> {
        let connection = self.connection();
        let mut rows = connection.prepare(
            "SELECT user, day, name, value FROM memory_count
             WHERE day BETWEEN ?1 AND ?2 AND (?3 IS NULL OR user = ?3)",
        )?;
        let mut rows = rows.query(params![query.from, query.to, query.user])?;
        let mut found = Vec::new();
        while let Some(row) = rows.next()? {
            found.push(CounterRow {
                user: row.get(0)?,
                day: row.get(1)?,
                counters: vec![(row.get(2)?, u64::try_from(row.get::<_, i64>(3)?)?)],
            });
        }
        Ok(found)
    }

    fn forget(&self, user: &str) -> Result<(), StoreError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM memory WHERE user = ?1", [user])?;
        transaction.execute("DELETE FROM memory_count WHERE user = ?1", [user])?;
        transaction.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SqliteStore;

    #[test]
    fn the_store_keeps_its_promises() {
        let folder = std::env::temp_dir().join(format!("yc-memory-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let store = SqliteStore::open(&folder.join("memory.db")).unwrap();
        let checked = quipu_embed::testing::check_store(&store);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
        checked.unwrap();
    }
}
