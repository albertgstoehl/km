use anyhow::{Context, Result};
use rusqlite::{Connection, params, OptionalExtension};
use crate::config::Config;
use regex::Regex;
use std::collections::HashSet;

pub fn extract_links(content: &str) -> Vec<String> {
    let re = Regex::new(r"\[\[(\d{14})\]\]").unwrap();
    let mut links = HashSet::new();

    for cap in re.captures_iter(content) {
        links.insert(cap[1].to_string());
    }

    links.into_iter().collect()
}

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

        // Extract and store links
        let links = extract_links(content);
        for to_id in links {
            self.conn.execute(
                "INSERT OR IGNORE INTO links (from_id, to_id) VALUES (?1, ?2)",
                params![id, to_id],
            )?;
        }

        Ok(())
    }

    pub fn get_links_from(&self, id: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT to_id FROM links WHERE from_id = ?1"
        )?;

        let links = stmt.query_map(params![id], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;

        Ok(links)
    }

    pub fn clear(&mut self) -> Result<()> {
        self.conn.execute("DELETE FROM notes", [])?;
        self.conn.execute("DELETE FROM links", [])?;
        self.conn.execute("DELETE FROM notes_fts", [])?;
        Ok(())
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>> {
        let mut stmt = self.conn.prepare(
            "SELECT notes.id, notes.content, snippet(notes_fts, 1, '**', '**', '...', 40) as snippet
             FROM notes_fts
             JOIN notes ON notes.id = notes_fts.id
             WHERE notes_fts MATCH ?1
             ORDER BY rank"
        )?;

        let results = stmt.query_map(params![query], |row| {
            Ok(SearchResult {
                id: row.get(0)?,
                content: row.get(1)?,
                snippet: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(results)
    }

    pub fn get_note(&self, id: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT content FROM notes WHERE id = ?1")?;
        let result = stmt.query_row(params![id], |row| row.get(0))
            .optional()?;
        Ok(result)
    }

    pub fn list_recent(&self, limit: usize) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, content FROM notes ORDER BY id DESC LIMIT ?1"
        )?;

        let notes = stmt.query_map(params![limit as i64], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(notes)
    }

    pub fn find_by_prefix(&self, prefix: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM notes WHERE id LIKE ?1 ORDER BY id"
        )?;

        let pattern = format!("{}%", prefix);
        let ids = stmt.query_map(params![pattern], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;

        Ok(ids)
    }

    pub fn get_outgoing_links(&self, source_id: &str) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT l.to_id,
                    COALESCE(
                        (SELECT substr(content, 1, 100) FROM notes WHERE id = l.to_id),
                        '[Note not indexed]'
                    ) as title
             FROM links l
             WHERE l.from_id = ?
             ORDER BY l.to_id"
        )?;

        let links = stmt.query_map([source_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(links)
    }

    pub fn get_backlinks(&self, target_id: &str) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT l.from_id,
                    COALESCE(
                        (SELECT substr(content, 1, 100) FROM notes WHERE id = l.from_id),
                        '[Note not indexed]'
                    ) as title
             FROM links l
             WHERE l.to_id = ?
             ORDER BY l.from_id DESC"
        )?;

        let backlinks = stmt.query_map([target_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(backlinks)
    }

    pub fn find_orphaned(&self) -> Result<Vec<(String, String)>> {
        let query = r#"
            SELECT n.id, n.content
            FROM notes n
            WHERE n.id NOT IN (SELECT from_id FROM links)
              AND n.id NOT IN (SELECT to_id FROM links)
            ORDER BY n.id DESC
        "#;

        let mut stmt = self.conn.prepare(query)?;
        let results = stmt.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        results.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn find_top_level(&self) -> Result<Vec<(String, String)>> {
        let query = r#"
            SELECT n.id, n.content
            FROM notes n
            WHERE n.id IN (SELECT to_id FROM links)
              AND n.id NOT IN (SELECT from_id FROM links)
            ORDER BY n.id DESC
        "#;

        let mut stmt = self.conn.prepare(query)?;
        let results = stmt.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        results.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn find_starter(&self) -> Result<Vec<(String, String)>> {
        let query = r#"
            SELECT n.id, n.content
            FROM notes n
            WHERE n.id IN (SELECT from_id FROM links)
              AND n.id NOT IN (SELECT to_id FROM links)
            ORDER BY n.id DESC
        "#;

        let mut stmt = self.conn.prepare(query)?;
        let results = stmt.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        results.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }
}

#[derive(Debug)]
pub struct SearchResult {
    pub id: String,
    pub content: String,
    pub snippet: String,
}
