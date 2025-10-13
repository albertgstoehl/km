use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::state::{GraphApp, ViewMode};

pub fn draw(f: &mut Frame, app: &GraphApp) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Content area
            Constraint::Length(3),  // Help bar
        ])
        .split(f.area());

    draw_header(f, chunks[0], app);

    match app.view_mode {
        ViewMode::Content => draw_content_view(f, chunks[1], app),
        ViewMode::Links => draw_links_view(f, chunks[1], app),
    }

    draw_help_bar(f, chunks[2], app);
}

fn draw_header(f: &mut Frame, area: Rect, app: &GraphApp) {
    let title_text = format!(
        "{} • {}",
        app.current_note_id,
        extract_title(&app.current_note_content)
    );

    let view_indicator = match app.view_mode {
        ViewMode::Content => "[Content] Links",
        ViewMode::Links => "Content [Links]",
    };

    let header = Paragraph::new(Line::from(vec![
        Span::raw(&title_text),
        Span::raw("          "),
        Span::styled(view_indicator, Style::default().fg(Color::Cyan)),
    ]))
    .block(Block::default().borders(Borders::ALL).title(" km graph "));

    f.render_widget(header, area);
}

fn draw_content_view(f: &mut Frame, area: Rect, app: &GraphApp) {
    let content_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),     // Content
            Constraint::Length(1),  // Link summary
        ])
        .split(area);

    // Content
    let content = Paragraph::new(app.current_note_content.as_str())
        .block(Block::default().borders(Borders::ALL))
        .wrap(Wrap { trim: true })
        .scroll((app.content_scroll as u16, 0));

    f.render_widget(content, content_area[0]);

    // Link summary
    let summary = format!(
        "→ {} outgoing links  ← {} backlinks",
        app.outgoing_links.len(),
        app.backlinks.len()
    );
    let summary_widget = Paragraph::new(summary)
        .style(Style::default().fg(Color::DarkGray));

    f.render_widget(summary_widget, content_area[1]);
}

fn draw_links_view(f: &mut Frame, area: Rect, app: &GraphApp) {
    let mut items = Vec::new();

    // Outgoing links
    if !app.outgoing_links.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            format!("→ References ({}):", app.outgoing_links.len()),
            Style::default().fg(Color::Yellow),
        ))));

        for (idx, (note_id, title)) in app.outgoing_links.iter().enumerate() {
            let is_selected = idx == app.selected_link;
            let prefix = if is_selected { "❯ " } else { "  " };
            let style = if is_selected {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let line_text = format!("{}{:<2} {:<40} {}",
                prefix, idx + 1, truncate(title, 40), note_id);
            items.push(ListItem::new(Line::from(Span::styled(line_text, style))));
        }

        items.push(ListItem::new(""));
    }

    // Backlinks
    if !app.backlinks.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            format!("← Referenced by ({}):", app.backlinks.len()),
            Style::default().fg(Color::Magenta),
        ))));

        let backlink_offset = app.outgoing_links.len();
        for (idx, (note_id, title)) in app.backlinks.iter().enumerate() {
            let global_idx = backlink_offset + idx;
            let is_selected = global_idx == app.selected_link;
            let prefix = if is_selected { "❯ " } else { "  " };
            let style = if is_selected {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let line_text = format!("{}{:<2} {:<40} {}",
                prefix, global_idx + 1, truncate(title, 40), note_id);
            items.push(ListItem::new(Line::from(Span::styled(line_text, style))));
        }
    }

    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No links yet",
            Style::default().fg(Color::DarkGray),
        ))));
    }

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(list, area);
}

fn draw_help_bar(f: &mut Frame, area: Rect, app: &GraphApp) {
    let help_text = match app.view_mode {
        ViewMode::Content => "Tab: links • b: back • q: quit",
        ViewMode::Links => "Tab: content • Enter: follow • b: back • q: quit",
    };

    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(help, area);
}

fn extract_title(content: &str) -> String {
    content
        .lines()
        .find(|line| line.trim().starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim())
        .unwrap_or("[Untitled]")
        .to_string()
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
