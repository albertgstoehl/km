# Find Interactive TUI Implementation Plan

> **For Claude:** Use `${SUPERPOWERS_SKILLS_ROOT}/skills/collaboration/executing-plans/SKILL.md` to implement this plan task-by-task.

**Goal:** Add interactive mode to `km find` command with TUI for selecting results, preview, and navigation to graph view.

**Architecture:** Reuse TUI components from `km graph` (ratatui, crossterm). Add `-i` flag to `km find` that opens interactive selection interface with preview pane.

**Tech Stack:** Rust, ratatui (existing), crossterm (existing), no new dependencies

---

## Task 1: Add Find Interactive Module Structure

**Files:**
- Create: `src/find_tui/mod.rs`
- Create: `src/find_tui/state.rs`
- Create: `src/find_tui/ui.rs`
- Modify: `src/lib.rs`

**Step 1: Create find_tui module files**

Create `src/find_tui/mod.rs`:

```rust
pub mod state;
pub mod ui;

pub use state::FindApp;
```

Create `src/find_tui/state.rs`:

```rust
use crate::index::SearchResult;

pub struct FindApp {
    pub results: Vec<SearchResult>,
    pub selected: usize,
    pub preview_scroll: usize,
    pub should_quit: bool,
    pub action: Option<Action>,
}

pub enum Action {
    OpenInGraph(String),  // Open note ID in graph
    ViewContent(String),  // Show full content
}

impl FindApp {
    pub fn new(results: Vec<SearchResult>) -> Self {
        Self {
            results,
            selected: 0,
            preview_scroll: 0,
            should_quit: false,
            action: None,
        }
    }

    pub fn move_down(&mut self) {
        if self.selected < self.results.len().saturating_sub(1) {
            self.selected += 1;
            self.preview_scroll = 0;
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
            self.preview_scroll = 0;
        }
    }

    pub fn scroll_preview_down(&mut self) {
        self.preview_scroll += 1;
    }

    pub fn scroll_preview_up(&mut self) {
        if self.preview_scroll > 0 {
            self.preview_scroll -= 1;
        }
    }

    pub fn select_current(&mut self, action_type: Action) {
        if let Some(result) = self.results.get(self.selected) {
            self.action = Some(match action_type {
                Action::OpenInGraph(_) => Action::OpenInGraph(result.id.clone()),
                Action::ViewContent(_) => Action::ViewContent(result.id.clone()),
            });
        }
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
```

Create `src/find_tui/ui.rs`:

```rust
use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::FindApp;

pub fn draw<B: Backend>(f: &mut Frame<B>, app: &FindApp) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),      // Header
            Constraint::Percentage(40), // Results list
            Constraint::Percentage(50), // Preview
            Constraint::Length(3),      // Help
        ])
        .split(f.size());

    draw_header(f, chunks[0], app);
    draw_results(f, chunks[1], app);
    draw_preview(f, chunks[2], app);
    draw_help(f, chunks[3]);
}

fn draw_header<B: Backend>(f: &mut Frame<B>, area: Rect, app: &FindApp) {
    let header = Paragraph::new(format!(
        "km find - {} results",
        app.results.len()
    ))
    .block(Block::default().borders(Borders::ALL).title("Search Results"));

    f.render_widget(header, area);
}

fn draw_results<B: Backend>(f: &mut Frame<B>, area: Rect, app: &FindApp) {
    let items: Vec<ListItem> = app
        .results
        .iter()
        .enumerate()
        .map(|(i, result)| {
            let title = extract_title(&result.content);
            let content = format!("{}. [{}] {}", i + 1, result.id, title);

            let style = if i == app.selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Results"))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD));

    f.render_widget(list, area);
}

fn draw_preview<B: Backend>(f: &mut Frame<B>, area: Rect, app: &FindApp) {
    let preview_text = if let Some(result) = app.results.get(app.selected) {
        let lines: Vec<&str> = result.content.lines().collect();
        let start = app.preview_scroll;
        let visible_lines: Vec<Line> = lines
            .iter()
            .skip(start)
            .take((area.height as usize).saturating_sub(2))
            .map(|line| Line::from(line.to_string()))
            .collect();

        visible_lines
    } else {
        vec![Line::from("No preview available")]
    };

    let preview = Paragraph::new(preview_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Preview (line {})", app.preview_scroll + 1)),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(preview, area);
}

fn draw_help<B: Backend>(f: &mut Frame<B>, area: Rect) {
    let help = Paragraph::new("↑/k ↓/j: navigate  Enter: graph  v: content  PgUp/PgDn: scroll  q: quit")
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(help, area);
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

**Step 2: Register module in lib.rs**

Modify `src/lib.rs`:

```rust
pub mod find_tui;
```

**Step 3: Test compilation**

```bash
cd /home/ags/km/.worktrees/find-interactive
cargo build
```

Expected: Compiles successfully

**Step 4: Commit**

```bash
cd /home/ags/km/.worktrees/find-interactive
git add src/find_tui/ src/lib.rs
git commit -m "feat: add find TUI module structure

- Create FindApp state management
- Create TUI rendering for results and preview
- Reuse ratatui components from graph module

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Add Interactive Mode to Find Command

**Files:**
- Modify: `src/commands/find.rs`
- Modify: `src/main.rs`

**Step 1: Add -i flag to CLI**

Modify `src/main.rs` in the `Find` subcommand:

```rust
Find {
    /// Search query
    query: Option<String>,

    /// Interactive mode with TUI
    #[arg(short = 'i', long)]
    interactive: bool,

    // ... existing flags
}
```

**Step 2: Implement interactive mode in find command**

Modify `src/commands/find.rs`:

```rust
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::{config, find_tui::FindApp, find_tui::ui, index, scanner};

pub fn execute(
    query: Option<&str>,
    interactive: bool,
    orphaned: bool,
    top_level: bool,
    starter: bool,
) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    // Get results
    let results = if orphaned {
        let notes = index.find_orphaned()?;
        convert_to_search_results(notes)
    } else if top_level {
        let notes = index.find_top_level()?;
        convert_to_search_results(notes)
    } else if starter {
        let notes = index.find_starter()?;
        convert_to_search_results(notes)
    } else if let Some(q) = query {
        index.search(q)?
    } else {
        anyhow::bail!("Provide a search query or use --orphaned, --top-level, or --starter");
    };

    if results.is_empty() {
        println!("No notes found");
        return Ok(());
    }

    // Choose display mode
    if interactive {
        run_interactive(results, &index)?;
    } else {
        print_results(&results);
    }

    Ok(())
}

fn run_interactive(results: Vec<crate::index::SearchResult>, index: &crate::index::Index) -> Result<()> {
    let mut app = FindApp::new(results);

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Event loop
    let result = loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        if app.should_quit {
            break Ok(());
        }

        if let Some(action) = &app.action {
            match action {
                crate::find_tui::state::Action::OpenInGraph(note_id) => {
                    // Exit TUI and open graph
                    disable_raw_mode()?;
                    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                    terminal.show_cursor()?;

                    // Open graph for this note
                    crate::commands::graph::execute(Some(note_id.clone()))?;
                    return Ok(());
                }
                crate::find_tui::state::Action::ViewContent(note_id) => {
                    // Show full content
                    disable_raw_mode()?;
                    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                    terminal.show_cursor()?;

                    let content = index.get_note(note_id)?.unwrap_or_else(|| "Note not found".to_string());
                    println!("{}", content);
                    return Ok(());
                }
            }
        }

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.quit(),
                    KeyCode::Down | KeyCode::Char('j') => app.move_down(),
                    KeyCode::Up | KeyCode::Char('k') => app.move_up(),
                    KeyCode::PageDown => {
                        for _ in 0..5 {
                            app.scroll_preview_down();
                        }
                    }
                    KeyCode::PageUp => {
                        for _ in 0..5 {
                            app.scroll_preview_up();
                        }
                    }
                    KeyCode::Enter => {
                        app.select_current(crate::find_tui::state::Action::OpenInGraph(String::new()));
                    }
                    KeyCode::Char('v') => {
                        app.select_current(crate::find_tui::state::Action::ViewContent(String::new()));
                    }
                    _ => {}
                }
            }
        }
    };

    // Cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn print_results(results: &[crate::index::SearchResult]) {
    println!("Found {} notes:\n", results.len());

    for (i, result) in results.iter().enumerate() {
        let title = extract_title(&result.content);
        let clean_snippet = clean_markdown_snippet(&result.snippet);

        println!("{}. [{}] {}", i + 1, result.id, title);
        println!("   {}...\n", clean_snippet);
    }
}

fn convert_to_search_results(notes: Vec<(String, String)>) -> Vec<crate::index::SearchResult> {
    notes
        .into_iter()
        .map(|(id, content)| crate::index::SearchResult {
            id,
            content: content.clone(),
            snippet: content.lines().take(3).collect::<Vec<_>>().join(" "),
        })
        .collect()
}

// ... keep existing helper functions
```

**Step 3: Update main.rs**

Modify `src/main.rs`:

```rust
Commands::Find { query, interactive, orphaned, top_level, starter } => {
    commands::find::execute(query.as_deref(), interactive, orphaned, top_level, starter)?;
}
```

**Step 4: Test interactive mode**

```bash
cd /home/ags/km/.worktrees/find-interactive
cargo build
cargo run -- find "test" -i
```

Expected: Opens TUI with results, can navigate, preview scrolls

**Step 5: Commit**

```bash
cd /home/ags/km/.worktrees/find-interactive
git add src/commands/find.rs src/main.rs
git commit -m "feat: implement interactive find mode

- Add -i flag for interactive TUI
- Integrate find TUI with results display
- Support Enter to open in graph, v to view content
- Handle keyboard navigation and scrolling

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Test and Polish Interactive Mode

**Files:**
- Test: Manual testing of all interactions

**Step 1: Test keyboard navigation**

```bash
cd /home/ags/km/.worktrees/find-interactive
cargo run -- find "zettelkasten" -i
```

Test:
- ↑/k and ↓/j move selection
- Preview updates on selection change
- PgUp/PgDn scroll preview
- Enter opens graph view
- v shows full content
- q/Esc quits

**Step 2: Test with structure flags**

```bash
cargo run -- find --orphaned -i
cargo run -- find --top-level -i
cargo run -- find --starter -i
```

Expected: Interactive mode works with all structure queries

**Step 3: Test edge cases**

```bash
cargo run -- find "nonexistent" -i   # No results
cargo run -- find "test" -i          # Single result
cargo run -- find "a" -i             # Many results
```

Expected: Handles all cases gracefully

**Step 4: Commit if fixes needed**

```bash
cd /home/ags/km/.worktrees/find-interactive
git add .
git commit -m "fix: polish interactive mode edge cases

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Summary

**Completed:**
- ✅ Created find TUI module with state and rendering
- ✅ Added -i flag for interactive mode
- ✅ Integrated with graph command (Enter to open)
- ✅ Added content view option (v key)
- ✅ Full keyboard navigation

**Testing:**
```bash
km find "query"              # Normal output
km find "query" -i           # Interactive TUI
km find --orphaned -i        # Interactive structure query
```

**Next Steps:**
- Merge to main or continue with vector search implementation
