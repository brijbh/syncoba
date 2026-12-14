//! One row per run. Each checkpoint replaces the complete snapshot in a single
//! SQLite transaction so readers cannot observe half of a state transition.
use super::*;
use rusqlite::{params, Connection};
use std::path::PathBuf;
#[derive(Clone)]
pub struct Journal(pub PathBuf);
impl Journal {
    fn open(&self) -> Result<Connection> {
        let db = Connection::open(&self.0)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS runs(id INTEGER PRIMARY KEY, snapshot TEXT NOT NULL)",
        )?;
        Ok(db)
    }
    pub fn save(&self, id: i64, data: &str) -> Result<()> {
        self.open()?.execute("INSERT INTO runs VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET snapshot=excluded.snapshot",params![id,data])?;
        Ok(())
    }
    pub fn history(&self) -> Result<Vec<String>> {
        let db = self.open()?;
        let mut statement = db.prepare("SELECT snapshot FROM runs ORDER BY id DESC LIMIT 100")?;
        let rows = statement
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(rows)
    }
}
