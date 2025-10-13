use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::{config, graph::GraphApp, graph::ui, index, scanner};

pub fn execute(note_id: Option<String>) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Lazy index rebuild if empty
    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    // Determine starting note
    let start_note_id = if let Some(id) = note_id {
        id
    } else {
        // Get most recent note
        let recent = index.list_recent(1)?;
        if recent.is_empty() {
            anyhow::bail!("No notes yet. Create one with: km new");
        }
        recent[0].0.clone()
    };

    // Load initial note data
    let mut app = GraphApp::new(start_note_id.clone());
    load_note_data(&mut app, &index)?;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Main event loop
    let res = run_app(&mut terminal, &mut app, &index);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut GraphApp,
    index: &index::Index,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if app.should_quit {
            break;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => app.quit(),
                    KeyCode::Char('b') => {
                        if app.go_back() {
                            load_note_data(app, index)?;
                        }
                    }
                    KeyCode::Tab => app.toggle_view(),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if matches!(app.view_mode, crate::graph::state::ViewMode::Links) {
                            app.move_selection_down();
                        } else {
                            app.content_scroll += 1;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if matches!(app.view_mode, crate::graph::state::ViewMode::Links) {
                            app.move_selection_up();
                        } else if app.content_scroll > 0 {
                            app.content_scroll -= 1;
                        }
                    }
                    KeyCode::Enter => {
                        if matches!(app.view_mode, crate::graph::state::ViewMode::Links) {
                            if let Some(note_id) = app.get_selected_note_id() {
                                let next_id = note_id.clone();
                                app.navigate_to(next_id);
                                load_note_data(app, index)?;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

fn load_note_data(app: &mut GraphApp, index: &index::Index) -> Result<()> {
    // Load note content
    app.current_note_content = index
        .get_note(&app.current_note_id)?
        .unwrap_or_else(|| "[Note not found]".to_string());

    // Load outgoing links
    app.outgoing_links = index.get_outgoing_links(&app.current_note_id)?;

    // Load backlinks
    app.backlinks = index.get_backlinks(&app.current_note_id)?;

    // Reset selection
    app.selected_link = 0;
    app.content_scroll = 0;

    Ok(())
}
