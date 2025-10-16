# km - Knowledge Management CLI

A minimal Zettelkasten-style knowledge management system implemented in Rust.

## Features

- **Timestamp-based IDs**: Notes use `YYYYMMDDHHmmss.md` format for natural chronological ordering
- **Full-text search**: SQLite FTS5 index for fast content search with numbered results and clean snippets
- **Semantic search**: AI-powered vector search to find conceptually similar notes (using local embeddings)
- **Graph structure queries**: Find orphaned, top-level, or starter notes to analyze your knowledge graph
- **Interactive graph browser**: TUI for visually exploring note connections
- **Fuzzy note matching**: Find notes by exact ID, prefix, or content search
- **Git integration**: Automatic commits and sync with remote repository
- **Literature notes**: Special note type for tracking references
- **Markdown-first**: Files are the source of truth, index is lazily rebuilt

## Installation

### Pre-built Binaries

Download the latest binary from the [releases page](https://your-forgejo-url.com/user/km/releases):

```bash
# Download latest release (Linux x86_64)
curl -L -o km https://your-forgejo-url.com/user/km/releases/latest/download/km-linux-x86_64

# Make executable
chmod +x km

# Move to PATH
sudo mv km /usr/local/bin/
```

### Build from Source

Requires Rust 1.70+ (uses 2021 edition):

```bash
git clone https://your-forgejo-url.com/user/km.git
cd km
cargo build --release
sudo cp target/release/km /usr/local/bin/
```

## Setup

Run the interactive setup:

```bash
km init
```

This will:
1. Ask where to store your notes (default: `~/notes`)
2. Ask whether to create a new repository or clone an existing one
3. If cloning, prompt for the repository URL
4. If new repo, initialize git and configure user info if needed
5. Save configuration to `~/.config/km/config.toml`

That's it! No environment variables needed.

### Advanced: Multiple Note Repositories

If you want multiple separate note repositories:

1. Use different note paths during `km init`
2. Or manually edit `~/.config/km/config.toml` to switch between paths

## Configuration

Configuration is stored in `~/.config/km/config.toml`:

```toml
notes_path = "/home/user/notes"
auto_sync = true
git_remote = "origin"
```

Edit this file directly to change settings, or run `km init` again to reconfigure.

## Usage

### Create a new note

```bash
km new [TITLE]
```

Opens your `$EDITOR` to create a new note with a timestamp ID. If title is provided, pre-populates the note with a markdown heading.

### Search notes

```bash
km find <QUERY>
```

Full-text search across all notes using FTS5. Returns matching notes with numbered results, clean titles, and readable snippets.

**Structure queries:**

```bash
km find --orphaned     # Find unlinked notes (no links in or out)
km find --top-level    # Find notes with only backlinks (endpoints)
km find --starter      # Find notes with only outgoing links (entry points)
```

These structure queries help you analyze your knowledge graph and find notes that may need more connections.

### Semantic/Vector search

```bash
km vector "<CONCEPT>"
```

Search notes by semantic meaning rather than exact keywords. Uses AI embeddings to find conceptually similar notes.

**Examples:**
```bash
km vector "authentication patterns"           # Find notes about auth concepts
km vector "zettelkasten workflow" --limit 5   # Limit results
km vector "machine learning" -i               # Interactive TUI mode
```

**First run:** The embedding model (~23MB) will be downloaded automatically from HuggingFace and cached locally.

**How it works:** Vector search finds notes based on meaning, not just matching words. For example, searching for "authentication" will also find notes about "login", "credentials", and "security" even if they don't contain the exact word "authentication".

### Browse note graph

```bash
km graph [NOTE]
```

Interactive TUI for browsing the note graph. Navigate through links and backlinks visually. If a note ID is provided, starts from that note; otherwise starts from a recent note.

### Show a specific note

```bash
km show <NOTE>
```

Display a note's content. Supports fuzzy matching:
- Exact ID: `km show 20251013143000`
- Prefix: `km show 202510131430` (if unambiguous)
- Content search: `km show "luhmann"` (if unique match)

### List recent notes

```bash
km ls [COUNT]
```

List the most recent notes (default: 10).

### Import existing files

```bash
km add <FILE>
```

Import an existing markdown file into the notes directory with a new timestamp ID.

### Create literature notes

```bash
km lit <CITATION> [--title TITLE] [--note NOTE_ID]
```

Create a literature reference note with citation info and optional link to related note.

### Sync with remote

```bash
km sync
```

Pull and push notes to git remote.

### Rebuild index

```bash
km reindex
```

Force rebuild of the SQLite search index from markdown files. Also generates embeddings for all notes for semantic search.

## Architecture

- **Markdown files**: Source of truth, stored in configured notes directory
- **SQLite index**: `.km/index.db` for fast search and metadata
- **FTS5 search**: Full-text keyword search (`km find`)
- **Vector search**: Semantic search using fastembed + sqlite-vec (`km vector`)
- **Lazy indexing**: Index rebuilt automatically when empty
- **Git integration**: Every note operation commits to git
- **Config file**: Settings stored in `~/.config/km/config.toml`

## Dependencies

Vector search dependencies (automatically managed by Cargo):
- **fastembed**: Local embedding generation (~23MB model, first run only)
- **sqlite-vec**: Vector similarity search extension
- **No external APIs**: Everything runs locally and offline

The embedding model is downloaded once on first use and cached in `~/.cache/fastembed/`.

## Development

Run tests:
```bash
cargo test
```

Build:
```bash
cargo build --release
```

## License

MIT
