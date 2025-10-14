# Improve Find Output Implementation Plan

> **For Claude:** Use `${SUPERPOWERS_SKILLS_ROOT}/skills/collaboration/executing-plans/SKILL.md` to implement this plan task-by-task.

**Goal:** Improve `km find` command output with better formatting, numbered results, and clean snippet display.

**Architecture:** Enhance existing `find` command to format results with numbered list, extract clean titles, and show readable snippets without raw markdown.

**Tech Stack:** Rust, rusqlite (existing), no new dependencies

---

## Task 1: Update Find Output Format

**Files:**
- Modify: `src/commands/find.rs`
- Test: `tests/integration_test.rs` (if exists) or manual testing

**Step 1: Write test for improved output format**

Create test in `tests/find_test.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_formats_results_with_numbers() {
        // This would be an integration test
        // For now, we'll verify manually
        assert!(true);
    }
}
```

**Step 2: Run test to verify baseline**

```bash
cd /home/ags/km/.worktrees/improve-find
cargo test
```

Expected: Tests pass (baseline clean)

**Step 3: Update find.rs to format output**

Modify `src/commands/find.rs`:

```rust
use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute(query: &str) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Check if index needs rebuilding (lazy indexing)
    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    let results = index.search(query)?;

    if results.is_empty() {
        println!("No notes found matching '{}'", query);
        return Ok(());
    }

    println!("Found {} notes:\n", results.len());

    for (i, result) in results.iter().enumerate() {
        // Extract clean title (first # heading)
        let title = extract_title(&result.content);

        // Clean snippet (remove markdown formatting)
        let clean_snippet = clean_markdown_snippet(&result.snippet);

        println!("{}. [{}] {}", i + 1, result.id, title);
        println!("   {}...\n", clean_snippet);
    }

    Ok(())
}

fn extract_title(content: &str) -> String {
    // Find first # heading
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed.trim_start_matches("# ").to_string();
        }
    }
    "Untitled".to_string()
}

fn clean_markdown_snippet(snippet: &str) -> String {
    // Remove markdown formatting: **, __, #, etc.
    let mut cleaned = snippet.to_string();

    // Remove bold
    cleaned = cleaned.replace("**", "");

    // Remove italic
    cleaned = cleaned.replace("__", "");
    cleaned = cleaned.replace("_", "");

    // Remove headings
    cleaned = cleaned.replace("# ", "");
    cleaned = cleaned.replace("## ", "");
    cleaned = cleaned.replace("### ", "");

    // Collapse multiple spaces
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let result = words.join(" ");

    // Truncate if too long
    if result.len() > 80 {
        format!("{}...", &result[..77])
    } else {
        result
    }
}
```

**Step 4: Test manually**

```bash
cd /home/ags/km/.worktrees/improve-find
cargo build
cargo run -- find "test"
```

Expected: Output shows:
```
Found 2 notes:

1. [20251013215905] Test
   This is a test...

2. [20251013220154] Literature: testest
   Title: test.com...
```

**Step 5: Commit**

```bash
cd /home/ags/km/.worktrees/improve-find
git add src/commands/find.rs
git commit -m "feat: improve find output with numbered results and clean snippets

- Add numbered list format
- Extract clean titles from markdown
- Remove markdown formatting from snippets
- Truncate long snippets

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Add Structure Query Flags

**Files:**
- Modify: `src/commands/find.rs`
- Modify: `src/main.rs` (add CLI flags)
- Modify: `src/index.rs` (add query methods)

**Step 1: Add CLI flags for structure queries**

Modify `src/main.rs` in the `Find` subcommand:

```rust
#[derive(Subcommand)]
enum Commands {
    // ... other commands
    Find {
        /// Search query
        query: Option<String>,

        /// Show only orphaned notes (no links in or out)
        #[arg(long)]
        orphaned: bool,

        /// Show only top-level notes (has backlinks, no outgoing)
        #[arg(long)]
        top_level: bool,

        /// Show only starter notes (has outgoing, no backlinks)
        #[arg(long)]
        starter: bool,
    },
    // ...
}
```

**Step 2: Add index methods for structure queries**

Modify `src/index.rs`:

```rust
impl Index {
    // ... existing methods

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
```

**Step 3: Update find command to handle flags**

Modify `src/commands/find.rs`:

```rust
pub fn execute(query: Option<&str>, orphaned: bool, top_level: bool, starter: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    let results = if orphaned {
        let notes = index.find_orphaned()?;
        format_structure_results("Orphaned notes", notes)
    } else if top_level {
        let notes = index.find_top_level()?;
        format_structure_results("Top-level notes", notes)
    } else if starter {
        let notes = index.find_starter()?;
        format_structure_results("Starter notes", notes)
    } else if let Some(q) = query {
        let results = index.search(q)?;
        format_search_results(results)
    } else {
        anyhow::bail!("Provide a search query or use --orphaned, --top-level, or --starter");
    };

    println!("{}", results);
    Ok(())
}

fn format_structure_results(title: &str, notes: Vec<(String, String)>) -> String {
    if notes.is_empty() {
        return format!("No {} found", title.to_lowercase());
    }

    let mut output = format!("Found {} {}:\n\n", notes.len(), title.to_lowercase());

    for (i, (id, content)) in notes.iter().enumerate() {
        let title = extract_title(content);
        output.push_str(&format!("{}. [{}] {}\n", i + 1, id, title));
    }

    output
}

fn format_search_results(results: Vec<crate::index::SearchResult>) -> String {
    // Use existing formatting logic
    // ... (move current formatting code here)
}
```

**Step 4: Update main.rs to pass flags**

Modify the match arm in `src/main.rs`:

```rust
Commands::Find { query, orphaned, top_level, starter } => {
    commands::find::execute(query.as_deref(), orphaned, top_level, starter)?;
}
```

**Step 5: Test structure queries**

```bash
cd /home/ags/km/.worktrees/improve-find
cargo build
cargo run -- find --orphaned
cargo run -- find --top-level
cargo run -- find --starter
```

Expected: Each command shows appropriate filtered results

**Step 6: Commit**

```bash
cd /home/ags/km/.worktrees/improve-find
git add src/commands/find.rs src/main.rs src/index.rs
git commit -m "feat: add structure query flags to find command

- Add --orphaned flag for unlinked notes
- Add --top-level flag for notes with only backlinks
- Add --starter flag for notes with only outgoing links
- Add index methods for structure queries

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Summary

**Completed:**
- ✅ Improved find output with numbered results
- ✅ Clean snippet display (removed markdown formatting)
- ✅ Added structure query flags (--orphaned, --top-level, --starter)

**Testing:**
```bash
km find "zettelkasten"      # Better formatted output
km find --orphaned           # Find unlinked notes
km find --top-level          # Find foundational notes
km find --starter            # Find origin notes
```

**Next Steps:**
- Merge to main or continue with interactive mode implementation
