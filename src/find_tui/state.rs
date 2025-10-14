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
