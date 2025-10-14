# Vector Semantic Search Implementation Plan

> **For Claude:** Use `${SUPERPOWERS_SKILLS_ROOT}/skills/collaboration/executing-plans/SKILL.md` to implement this plan task-by-task.

**Goal:** Add semantic/vector search to km using `fastembed-rs` for embeddings and `sqlite-vec` for vector storage and similarity search.

**Architecture:** Generate 384-dim embeddings using fastembed's all-MiniLM-L6-v2 model, store in sqlite-vec virtual table, perform KNN similarity search. Reuse interactive TUI components from find command for `km vector -i`.

**Tech Stack:** Rust, fastembed-rs 3.11, sqlite-vec 0.1, rusqlite (existing), ratatui (existing)

---

## Task 1: Add Dependencies and Initialize sqlite-vec

**Files:**
- Modify: `Cargo.toml`
- Modify: `src/index.rs`
- Test: Manual verification

**Step 1: Add dependencies to Cargo.toml**

```toml
[dependencies]
# Existing dependencies...

# Vector embeddings
fastembed = "3.11"
sqlite-vec = "0.1"
zerocopy = { version = "0.7", features = ["derive"] }
```

**Step 2: Initialize sqlite-vec in index module**

Modify `src/index.rs`:

```rust
use rusqlite::Connection;
use anyhow::Result;

pub struct Index {
    pub conn: Connection,
}

impl Index {
    pub fn init(config: &crate::config::Config) -> Result<Self> {
        let db_path = config.index_path();
        let conn = Connection::open(&db_path)?;

        // Load sqlite-vec extension
        unsafe {
            sqlite_vec::load(&conn)?;
        }

        // Create tables
        Self::create_tables(&conn)?;

        Ok(Self { conn })
    }

    fn create_tables(conn: &Connection) -> Result<()> {
        // Existing notes table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL
            )",
            [],
        )?;

        // Existing links table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS links (
                from_id TEXT NOT NULL,
                to_id TEXT NOT NULL,
                PRIMARY KEY (from_id, to_id)
            )",
            [],
        )?;

        // New: Vector embeddings table
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS vec_notes USING vec0(
                note_id TEXT PRIMARY KEY,
                embedding FLOAT[384]
            )",
            [],
        )?;

        Ok(())
    }

    // ... rest of existing methods
}
```

**Step 3: Test compilation and initialization**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo build
```

Expected: Compiles successfully

**Step 4: Test sqlite-vec initialization**

```bash
cargo run -- reindex
```

Expected: Runs without errors, vec_notes table created

**Step 5: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add Cargo.toml src/index.rs
git commit -m "feat: add sqlite-vec dependency and initialize vec_notes table

- Add fastembed, sqlite-vec, zerocopy dependencies
- Load sqlite-vec extension in Index::init
- Create vec_notes virtual table for embeddings

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Create Embeddings Module

**Files:**
- Create: `src/embeddings.rs`
- Modify: `src/lib.rs`

**Step 1: Create embeddings module**

Create `src/embeddings.rs`:

```rust
use anyhow::Result;
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use std::sync::OnceLock;

static EMBEDDING_MODEL: OnceLock<TextEmbedding> = OnceLock::new();

/// Initialize the embedding model (lazy, cached)
fn get_model() -> Result<&'static TextEmbedding> {
    EMBEDDING_MODEL.get_or_try_init(|| {
        println!("Loading embedding model (first run may download ~23MB)...");

        let model = TextEmbedding::try_new(InitOptions {
            model_name: EmbeddingModel::AllMiniLML6V2,
            show_download_progress: true,
            ..Default::default()
        })?;

        println!("Model loaded successfully");
        Ok(model)
    })
}

/// Generate embedding for a single text
pub fn generate_embedding(text: &str) -> Result<Vec<f32>> {
    let model = get_model()?;

    let embeddings = model.embed(vec![text], None)?;

    if embeddings.is_empty() {
        anyhow::bail!("Failed to generate embedding");
    }

    Ok(embeddings[0].clone())
}

/// Generate embeddings for multiple texts (batched for efficiency)
pub fn generate_embeddings_batch(texts: Vec<&str>) -> Result<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }

    let model = get_model()?;
    let embeddings = model.embed(texts, None)?;

    Ok(embeddings)
}

/// Cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    dot_product / (magnitude_a * magnitude_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_embedding() {
        let embedding = generate_embedding("test text").unwrap();
        assert_eq!(embedding.len(), 384);
        assert!(embedding.iter().all(|&x| x.is_finite()));
    }

    #[test]
    fn test_cosine_similarity() {
        let vec1 = vec![1.0, 0.0, 0.0];
        let vec2 = vec![1.0, 0.0, 0.0];
        let vec3 = vec![0.0, 1.0, 0.0];

        let sim1 = cosine_similarity(&vec1, &vec2);
        let sim2 = cosine_similarity(&vec1, &vec3);

        assert!((sim1 - 1.0).abs() < 0.001);
        assert!((sim2 - 0.0).abs() < 0.001);
    }
}
```

**Step 2: Register module in lib.rs**

Modify `src/lib.rs`:

```rust
pub mod embeddings;
```

**Step 3: Test embedding generation**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo test embeddings::tests::test_generate_embedding
```

Expected: Test passes (may download model on first run)

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add src/embeddings.rs src/lib.rs
git commit -m "feat: add embeddings module with fastembed

- Implement lazy model loading with OnceLock
- Add generate_embedding for single text
- Add generate_embeddings_batch for multiple texts
- Implement cosine_similarity helper
- Add unit tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Add Vector Storage Methods to Index

**Files:**
- Modify: `src/index.rs`

**Step 1: Add embedding storage method**

Modify `src/index.rs`:

```rust
impl Index {
    // ... existing methods

    /// Store embedding for a note
    pub fn store_embedding(&self, note_id: &str, embedding: &[f32]) -> Result<()> {
        // Convert Vec<f32> to bytes using zerocopy
        let embedding_bytes = bytemuck::cast_slice(embedding);

        self.conn.execute(
            "INSERT OR REPLACE INTO vec_notes (note_id, embedding) VALUES (?, ?)",
            rusqlite::params![note_id, embedding_bytes],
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
}
```

**Step 2: Add bytemuck dependency**

Add to `Cargo.toml`:

```toml
bytemuck = "1.14"
```

**Step 3: Test storage**

Create a test:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_storage() {
        let config = crate::config::Config::default();
        let index = Index::init(&config).unwrap();

        let embedding = vec![0.1_f32; 384];
        index.store_embedding("test123", &embedding).unwrap();

        let retrieved = index.get_embedding("test123").unwrap().unwrap();
        assert_eq!(retrieved.len(), 384);
        assert!((retrieved[0] - 0.1).abs() < 0.001);

        assert!(index.has_embedding("test123").unwrap());
        assert_eq!(index.count_embeddings().unwrap(), 1);
    }
}
```

**Step 4: Run test**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo test test_embedding_storage
```

Expected: Test passes

**Step 5: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add Cargo.toml src/index.rs
git commit -m "feat: add vector embedding storage methods

- Add store_embedding to save embeddings
- Add get_embedding to retrieve embeddings
- Add has_embedding and count_embeddings helpers
- Use bytemuck for efficient float serialization
- Add unit test

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 4: Implement Vector Search

**Files:**
- Modify: `src/index.rs`

**Step 1: Add vector search method**

Modify `src/index.rs`:

```rust
pub struct VectorSearchResult {
    pub note_id: String,
    pub content: String,
    pub similarity: f32,
}

impl Index {
    // ... existing methods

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

        let results = stmt.query_map(rusqlite::params![query_bytes, limit], |row| {
            let note_id: String = row.get(0)?;
            let distance: f32 = row.get(1)?;

            // Convert distance to similarity (1 - distance for cosine)
            let similarity = 1.0 - distance;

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
```

**Step 2: Test vector search**

Add test:

```rust
#[test]
fn test_vector_search() {
    let config = crate::config::Config::default();
    let index = Index::init(&config).unwrap();

    // Store some test embeddings
    let emb1 = vec![1.0; 384];
    let emb2 = vec![0.5; 384];

    index.store_embedding("note1", &emb1).unwrap();
    index.store_embedding("note2", &emb2).unwrap();

    // Add notes
    index.conn.execute(
        "INSERT INTO notes (id, content) VALUES (?, ?)",
        rusqlite::params!["note1", "Content 1"],
    ).unwrap();
    index.conn.execute(
        "INSERT INTO notes (id, content) VALUES (?, ?)",
        rusqlite::params!["note2", "Content 2"],
    ).unwrap();

    // Search with query similar to emb1
    let query = vec![0.9; 384];
    let results = index.vector_search(&query, 2).unwrap();

    assert!(results.len() >= 1);
    assert!(results[0].similarity > 0.0);
}
```

**Step 3: Run test**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo test test_vector_search
```

Expected: Test passes

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add src/index.rs
git commit -m "feat: implement vector similarity search

- Add vector_search method using sqlite-vec KNN
- Return results with similarity scores
- Convert distance to similarity (1 - distance)
- Add unit test

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 5: Create km vector Command

**Files:**
- Create: `src/commands/vector.rs`
- Modify: `src/commands/mod.rs`
- Modify: `src/main.rs`

**Step 1: Create vector command**

Create `src/commands/vector.rs`:

```rust
use anyhow::Result;
use crate::{config, embeddings, index, scanner};

pub fn execute(query: &str, limit: usize, interactive: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let index = index::Index::init(&config)?;

    // Check if embeddings exist
    let embedding_count = index.count_embeddings()?;
    if embedding_count == 0 {
        println!("No embeddings found. Run 'km reindex' to generate embeddings.");
        return Ok(());
    }

    println!("Searching {} notes...", embedding_count);

    // Generate query embedding
    let query_embedding = embeddings::generate_embedding(query)?;

    // Search
    let results = index.vector_search(&query_embedding, limit)?;

    if results.is_empty() {
        println!("No notes found");
        return Ok(());
    }

    if interactive {
        // TODO: Implement interactive mode (similar to find -i)
        println!("Interactive mode coming soon!");
        print_results(&results);
    } else {
        print_results(&results);
    }

    Ok(())
}

fn print_results(results: &[index::VectorSearchResult]) {
    println!("\nFound {} notes:\n", results.len());

    for (i, result) in results.iter().enumerate() {
        let title = extract_title(&result.content);
        let similarity_pct = (result.similarity * 100.0) as u32;

        println!("{}. [{}] {} ({}% match)",
            i + 1,
            result.note_id,
            title,
            similarity_pct
        );
    }
}

fn extract_title(content: &str) -> String {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed.trim_start_matches("# ").to_string();
        }
    }
    "Untitled".to_string()
}
```

**Step 2: Register command**

Modify `src/commands/mod.rs`:

```rust
pub mod vector;
```

**Step 3: Add CLI command**

Modify `src/main.rs`:

```rust
#[derive(Subcommand)]
enum Commands {
    // ... existing commands

    /// Semantic/vector search
    Vector {
        /// Search query
        query: String,

        /// Maximum results to return
        #[arg(short = 'l', long, default_value = "10")]
        limit: usize,

        /// Interactive mode with TUI
        #[arg(short = 'i', long)]
        interactive: bool,
    },
}

// In main match:
Commands::Vector { query, limit, interactive } => {
    commands::vector::execute(&query, limit, interactive)?;
}
```

**Step 4: Test command**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo build
cargo run -- vector "test query" --limit 5
```

Expected: Shows "No embeddings found" (need to generate first)

**Step 5: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add src/commands/vector.rs src/commands/mod.rs src/main.rs
git commit -m "feat: add km vector command for semantic search

- Create vector command with query and limit
- Generate query embedding and search
- Display results with similarity scores
- Placeholder for interactive mode

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 6: Auto-Generate Embeddings on Reindex

**Files:**
- Modify: `src/scanner.rs`

**Step 1: Update scanner to generate embeddings**

Modify `src/scanner.rs`:

```rust
impl Scanner {
    pub fn rebuild_index(&self, index: &mut crate::index::Index) -> Result<()> {
        println!("Scanning notes directory...");

        let notes_dir = &self.config.notes_path;
        let entries = std::fs::read_dir(notes_dir)?;

        let mut notes = Vec::new();

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("md") {
                let content = std::fs::read_to_string(&path)?;
                let id = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                notes.push((id, content));
            }
        }

        println!("Found {} notes", notes.len());

        // Clear existing data
        index.conn.execute("DELETE FROM notes", [])?;
        index.conn.execute("DELETE FROM links", [])?;
        index.conn.execute("DELETE FROM vec_notes", [])?;

        // Insert notes and extract links
        for (id, content) in &notes {
            index.insert_note(id, content)?;
            let links = extract_links(content);
            for link in links {
                index.insert_link(id, &link)?;
            }
        }

        // Generate embeddings
        println!("Generating embeddings...");

        let texts: Vec<&str> = notes.iter().map(|(_, content)| content.as_str()).collect();
        let embeddings = crate::embeddings::generate_embeddings_batch(texts)?;

        for ((id, _), embedding) in notes.iter().zip(embeddings.iter()) {
            index.store_embedding(id, embedding)?;
        }

        println!("✓ Indexed {} notes with embeddings", notes.len());

        Ok(())
    }
}

fn extract_links(content: &str) -> Vec<String> {
    // Existing link extraction logic
    Vec::new()
}
```

**Step 2: Test reindex**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo build
cargo run -- reindex
```

Expected:
```
Scanning notes directory...
Found X notes
Generating embeddings...
✓ Indexed X notes with embeddings
```

**Step 3: Test vector search after reindex**

```bash
cargo run -- vector "zettelkasten" --limit 5
```

Expected: Shows semantic search results with similarity scores

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add src/scanner.rs
git commit -m "feat: auto-generate embeddings during reindex

- Generate embeddings for all notes in batch
- Store embeddings in vec_notes table
- Clear vec_notes on reindex
- Show progress during embedding generation

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 7: Update README with Vector Search Documentation

**Files:**
- Modify: `README.md`

**Step 1: Add vector search section to README**

Add after "### Search notes" section:

```markdown
### Semantic/Vector search

```bash
km vector "<CONCEPT>"
```

Search notes by semantic meaning rather than exact keywords. Uses AI embeddings to find conceptually similar notes.

Examples:
- `km vector "authentication patterns"` - Find notes about auth even if they don't use those exact words
- `km vector "refresh tokens and security"` - Fuzzy concept search
- `km vector "zettelkasten" --limit 5` - Limit results

**First run:** The embedding model (~23MB) will be downloaded automatically from HuggingFace.

**Interactive mode:**
```bash
km vector "query" -i
```
Opens TUI for browsing results with preview (like `km find -i`).
```

**Step 2: Update Architecture section**

Update the Architecture section:

```markdown
## Architecture

- **Markdown files**: Source of truth, stored in configured notes directory
- **SQLite index**: `.km/index.db` for fast search and metadata
- **FTS5 search**: Full-text keyword search (`km find`)
- **Vector search**: Semantic search using fastembed + sqlite-vec (`km vector`)
- **Lazy indexing**: Index rebuilt automatically when empty
- **Git integration**: Every note operation commits to git
- **Config file**: Settings stored in `~/.config/km/config.toml`
```

**Step 3: Add Dependencies section**

Add new section:

```markdown
## Dependencies

- **fastembed**: Local embedding generation (~23MB model, first run only)
- **sqlite-vec**: Vector similarity search extension
- **No external APIs**: Everything runs locally

The embedding model is downloaded once on first use and cached in `~/.cache/fastembed/`.
```

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add README.md
git commit -m "docs: add vector search documentation

- Document km vector command usage
- Explain semantic vs keyword search
- Add first-run model download note
- Update architecture section

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 8: Add Interactive Mode to Vector Search

**Files:**
- Modify: `src/commands/vector.rs`

**Step 1: Implement interactive mode**

Modify `src/commands/vector.rs` to reuse find TUI:

```rust
use anyhow::Result;
use crate::{config, embeddings, index, scanner, find_tui};

pub fn execute(query: &str, limit: usize, interactive: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let index_db = index::Index::init(&config)?;

    let embedding_count = index_db.count_embeddings()?;
    if embedding_count == 0 {
        println!("No embeddings found. Run 'km reindex' to generate embeddings.");
        return Ok(());
    }

    println!("Searching {} notes...", embedding_count);

    let query_embedding = embeddings::generate_embedding(query)?;
    let results = index_db.vector_search(&query_embedding, limit)?;

    if results.is_empty() {
        println!("No notes found");
        return Ok(());
    }

    if interactive {
        // Convert to SearchResult format for TUI
        let search_results: Vec<crate::index::SearchResult> = results
            .iter()
            .map(|r| crate::index::SearchResult {
                id: r.note_id.clone(),
                content: r.content.clone(),
                snippet: r.content.lines().take(3).collect::<Vec<_>>().join(" "),
            })
            .collect();

        crate::commands::find::run_interactive(search_results, &index_db)?;
    } else {
        print_results(&results);
    }

    Ok(())
}

// ... rest of the file
```

**Step 2: Make run_interactive public in find.rs**

Modify `src/commands/find.rs`:

```rust
pub fn run_interactive(results: Vec<crate::index::SearchResult>, index: &crate::index::Index) -> Result<()> {
    // ... existing implementation
}
```

**Step 3: Test interactive mode**

```bash
cd /home/ags/km/.worktrees/vector-search
cargo build
cargo run -- vector "test" -i
```

Expected: Opens TUI with results, can navigate and select

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/vector-search
git add src/commands/vector.rs src/commands/find.rs
git commit -m "feat: add interactive mode to vector search

- Reuse find TUI for vector results
- Convert VectorSearchResult to SearchResult
- Make run_interactive public
- Full keyboard navigation support

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Summary

**Completed:**
- ✅ Added fastembed-rs and sqlite-vec dependencies
- ✅ Created embeddings module with model loading
- ✅ Implemented vector storage in sqlite-vec
- ✅ Built KNN similarity search
- ✅ Created `km vector` command
- ✅ Auto-generate embeddings on reindex
- ✅ Added interactive TUI mode
- ✅ Updated documentation

**Testing:**
```bash
km reindex                        # Generate embeddings
km vector "authentication"        # Semantic search
km vector "tokens" -i             # Interactive mode
km vector "concept" --limit 3     # Custom limit
```

**Performance:**
- First run: ~23MB model download
- Embedding generation: ~10-50ms per note
- Search: <10ms for reasonable collections
- Model loads in ~200-500ms (cached after first load)

**Next Steps:**
- Merge to main
- Test with real note collection
- Monitor performance with large datasets
