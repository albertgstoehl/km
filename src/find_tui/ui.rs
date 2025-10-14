use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::FindApp;

pub fn draw(f: &mut Frame, app: &FindApp) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),      // Header
            Constraint::Percentage(40), // Results list
            Constraint::Percentage(50), // Preview
            Constraint::Length(3),      // Help
        ])
        .split(f.area());

    draw_header(f, chunks[0], app);
    draw_results(f, chunks[1], app);
    draw_preview(f, chunks[2], app);
    draw_help(f, chunks[3]);
}

fn draw_header(f: &mut Frame, area: Rect, app: &FindApp) {
    let header = Paragraph::new(format!(
        "km find - {} results",
        app.results.len()
    ))
    .block(Block::default().borders(Borders::ALL).title("Search Results"));

    f.render_widget(header, area);
}

fn draw_results(f: &mut Frame, area: Rect, app: &FindApp) {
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

fn draw_preview(f: &mut Frame, area: Rect, app: &FindApp) {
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

fn draw_help(f: &mut Frame, area: Rect) {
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
