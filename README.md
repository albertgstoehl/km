# km - Knowledge Management CLI

A minimal Zettelkasten-style knowledge management system implemented in Rust.

## Features

- **Timestamp-based IDs**: Notes use `YYYYMMDDHHmmss.md` format for natural chronological ordering
- **Full-text search**: SQLite FTS5 index for fast content search
- **Fuzzy note matching**: Find notes by exact ID, prefix, or content search
- **Git integration**: Automatic commits and sync with remote repository
- **Literature notes**: Special note type for tracking references
- **Markdown-first**: Files are the source of truth, index is lazily rebuilt

## Installation

```bash
cargo install --path .
```

## Setup

1. Set the notes directory:
```bash
export KM_NOTES_PATH="$HOME/notes"
```

2. Initialize a git repository in your notes directory:
```bash
cd $HOME/notes
git init
```

3. (Optional) Configure auto-sync:
```bash
# Set remote for syncing
git remote add origin <your-repo-url>

# Enable auto-sync
export KM_AUTO_SYNC=true
```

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

Full-text search across all notes using FTS5. Returns matching notes with snippets.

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

Force rebuild of the SQLite search index from markdown files.

## Architecture

- **Markdown files**: Source of truth, stored in `$KM_NOTES_PATH`
- **SQLite index**: `.km/index.db` for fast search and metadata
- **Lazy indexing**: Index rebuilt automatically when empty
- **Git integration**: Every note operation commits to git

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
