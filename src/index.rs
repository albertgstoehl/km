use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use crate::config::Config;

pub struct Index {
    conn: Connection,
}

impl Index {
    pub fn init(config: &Config) -> Result<Self> {
        let conn = Connection::open(&config.index_db_path)
            .context("Failed to open index database")?;

        // Create notes table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                modified_at INTEGER NOT NULL,
                file_mtime INTEGER NOT NULL
            )",
            [],
        )?;

        // Create links table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS links (
                from_id TEXT NOT NULL,
                to_id TEXT NOT NULL,
                PRIMARY KEY (from_id, to_id)
            )",
            [],
        )?;

        // Create FTS5 virtual table for full-text search
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
                id UNINDEXED,
                content,
                content='notes',
                content_rowid='rowid'
            )",
            [],
        )?;

        Ok(Index { conn })
    }

    pub fn count_notes(&self) -> Result<usize> {
        let count: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM notes",
            [],
            |row| row.get(0)
        )?;
        Ok(count)
    }

    pub fn add_note(&mut self, id: &str, content: &str) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn.execute(
            "INSERT INTO notes (id, content, created_at, modified_at, file_mtime)
             VALUES (?1, ?2, ?3, ?3, ?3)",
            params![id, content, now],
        )?;

        // Add to FTS index
        self.conn.execute(
            "INSERT INTO notes_fts (rowid, id, content)
             SELECT rowid, id, content FROM notes WHERE id = ?1",
            params![id],
        )?;

        Ok(())
    }
}
