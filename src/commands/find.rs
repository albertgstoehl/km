use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::{config, find_tui::FindApp, find_tui::ui, index, scanner};

pub fn execute(query: &str, interactive: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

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

fn extract_title(content: &str) -> String {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed.trim_start_matches("# ").to_string();
        }
    }
    "Untitled".to_string()
}

fn clean_markdown_snippet(snippet: &str) -> String {
    snippet
        .replace("# ", "")
        .replace("## ", "")
        .replace("**", "")
        .replace("*", "")
        .chars()
        .take(100)
        .collect()
}
