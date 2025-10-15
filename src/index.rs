use anyhow::{Context, Result};
use rusqlite::{Connection, params, OptionalExtension};
use rusqlite::ffi::sqlite3_auto_extension;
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
    pub conn: Connection,
}

impl Index {
    pub fn init(config: &Config) -> Result<Self> {
        // Load sqlite-vec extension before opening connection
        unsafe {
            sqlite3_auto_extension(Some(std::mem::transmute(
                sqlite_vec::sqlite3_vec_init as *const ()
            )));
        }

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

        // Create vector embeddings table
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS vec_notes USING vec0(
                note_id TEXT PRIMARY KEY,
                embedding FLOAT[384]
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

    /// Add note with embedding generation
    pub fn add_note_with_embedding(&mut self, id: &str, content: &str) -> Result<()> {
        // Add note to database
        self.add_note(id, content)?;

        // Generate and store embedding
        let embedding = crate::embeddings::generate_embedding(content)?;
        self.store_embedding(id, &embedding)?;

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
        self.conn.execute("DELETE FROM vec_notes", [])?;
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

    /// Store embedding for a note
    pub fn store_embedding(&self, note_id: &str, embedding: &[f32]) -> Result<()> {
        // Convert Vec<f32> to bytes using bytemuck
        let embedding_bytes = bytemuck::cast_slice(embedding);

        self.conn.execute(
            "INSERT OR REPLACE INTO vec_notes (note_id, embedding) VALUES (?, ?)",
            params![note_id, embedding_bytes],
        )?;

        Ok(())
    }

    /// Get embedding for a note
    pub fn get_embedding(&self, note_id: &str) -> Result<Option<Vec<f32>>> {
        let mut stmt = self
            .conn
            .prepare("SELECT embedding FROM vec_notes WHERE note_id = ?")?;

        let result = stmt.query_row([note_id], |row| {
            let bytes: Vec<u8> = row.get(0)?;
            let floats: Vec<f32> = bytemuck::cast_slice(&bytes).to_vec();
            Ok(floats)
        });

        match result {
            Ok(embedding) => Ok(Some(embedding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Check if note has embedding
    pub fn has_embedding(&self, note_id: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM vec_notes WHERE note_id = ?",
            [note_id],
            |row| row.get(0),
        )?;

        Ok(count > 0)
    }

    /// Count total embeddings
    pub fn count_embeddings(&self) -> Result<usize> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM vec_notes", [], |row| row.get(0))?;

        Ok(count as usize)
    }

    /// Search notes by vector similarity
    pub fn vector_search(&self, query_embedding: &[f32], limit: usize) -> Result<Vec<VectorSearchResult>> {
        // Convert embedding to bytes
        let query_bytes = bytemuck::cast_slice(query_embedding);

        // Use sqlite-vec KNN search
        let mut stmt = self.conn.prepare(
            "SELECT note_id, distance
             FROM vec_notes
             WHERE embedding MATCH ?
             ORDER BY distance
             LIMIT ?",
        )?;

        let results = stmt.query_map(params![query_bytes, limit], |row| {
            let note_id: String = row.get(0)?;
            let distance: f32 = row.get(1)?;

            // sqlite-vec returns L2 distance where lower = more similar
            // Convert to similarity score where higher = more similar
            let similarity = -distance;

            Ok((note_id, similarity))
        })?;

        let mut search_results = Vec::new();

        for result in results {
            let (note_id, similarity) = result?;

            // Get note content
            if let Some(content) = self.get_note(&note_id)? {
                search_results.push(VectorSearchResult {
                    note_id,
                    content,
                    similarity,
                });
            }
        }

        Ok(search_results)
    }
}

#[derive(Debug)]
pub struct SearchResult {
    pub id: String,
    pub content: String,
    pub snippet: String,
}

#[derive(Debug)]
pub struct VectorSearchResult {
    pub note_id: String,
    pub content: String,
    pub similarity: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_index() -> (Index, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let notes_path = temp_dir.path().join("notes");
        std::fs::create_dir_all(&notes_path).unwrap();

        let config = Config::new(notes_path.to_str().unwrap()).unwrap();
        config.ensure_directories().unwrap();

        let index = Index::init(&config).unwrap();
        (index, temp_dir)
    }

    #[test]
    fn test_embedding_storage() {
        let (index, _temp_dir) = create_test_index();

        let embedding = vec![0.1_f32; 384];
        index.store_embedding("test123", &embedding).unwrap();

        let retrieved = index.get_embedding("test123").unwrap().unwrap();
        assert_eq!(retrieved.len(), 384);
        assert!((retrieved[0] - 0.1).abs() < 0.001);

        assert!(index.has_embedding("test123").unwrap());
        assert_eq!(index.count_embeddings().unwrap(), 1);
    }

    #[test]
    fn test_vector_search() {
        let (mut index, _temp_dir) = create_test_index();

        // Add test notes
        index.add_note("note1", "Content 1").unwrap();
        index.add_note("note2", "Content 2").unwrap();

        // Store some test embeddings
        let emb1 = vec![1.0; 384];
        let emb2 = vec![0.5; 384];

        index.store_embedding("note1", &emb1).unwrap();
        index.store_embedding("note2", &emb2).unwrap();

        // Search with query similar to emb1
        let query = vec![0.9; 384];
        let results = index.vector_search(&query, 2).unwrap();

        // Should return results
        assert_eq!(results.len(), 2);

        // Results should be ordered by similarity (higher = more similar)
        // note1 (1.0) should be more similar to query (0.9) than note2 (0.5)
        assert_eq!(results[0].note_id, "note1");
        assert!(results[0].similarity > results[1].similarity);
    }

    #[test]
    fn test_add_note_without_embedding_makes_note_unsearchable_by_vector() {
        let (mut index, _temp_dir) = create_test_index();

        // Add note without embedding (simulates km add/new/lit bug)
        index.add_note("note1", "Test content about rust programming").unwrap();

        // Verify note is in database
        assert_eq!(index.count_notes().unwrap(), 1);
        assert!(index.get_note("note1").unwrap().is_some());

        // BUG: Note has NO embedding
        assert_eq!(index.count_embeddings().unwrap(), 0);
        assert!(!index.has_embedding("note1").unwrap());

        // BUG: Vector search returns empty even though note exists
        let query = vec![0.5; 384];
        let results = index.vector_search(&query, 10).unwrap();
        assert_eq!(results.len(), 0, "Note without embedding should not be found by vector search");
    }

    #[test]
    fn test_add_note_with_embedding_makes_note_searchable_by_vector() {
        let (mut index, _temp_dir) = create_test_index();

        // Add note WITH embedding (correct behavior)
        index.add_note_with_embedding("note1", "Test content about rust programming").unwrap();

        // Verify note is in database
        assert_eq!(index.count_notes().unwrap(), 1);
        assert!(index.get_note("note1").unwrap().is_some());

        // Note SHOULD have embedding
        assert_eq!(index.count_embeddings().unwrap(), 1);
        assert!(index.has_embedding("note1").unwrap());

        // Vector search SHOULD find the note
        let query_embedding = crate::embeddings::generate_embedding("rust programming").unwrap();
        let results = index.vector_search(&query_embedding, 10).unwrap();
        assert_eq!(results.len(), 1, "Note with embedding should be found by vector search");
        assert_eq!(results[0].note_id, "note1");
    }
}
