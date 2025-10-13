use crate::types::NoteId;

#[derive(Debug, Clone, PartialEq)]
pub enum ViewMode {
    Content,
    Links,
}

pub struct GraphApp {
    pub current_note_id: NoteId,
    pub current_note_content: String,
    pub outgoing_links: Vec<(NoteId, String)>,  // (target_id, title)
    pub backlinks: Vec<(NoteId, String)>,       // (source_id, title)
    pub history: Vec<NoteId>,
    pub history_position: usize,
    pub view_mode: ViewMode,
    pub selected_link: usize,
    pub content_scroll: usize,
    pub should_quit: bool,
}

impl GraphApp {
    pub fn new(note_id: NoteId) -> Self {
        GraphApp {
            current_note_id: note_id.clone(),
            current_note_content: String::new(),
            outgoing_links: Vec::new(),
            backlinks: Vec::new(),
            history: vec![note_id],
            history_position: 0,
            view_mode: ViewMode::Content,
            selected_link: 0,
            content_scroll: 0,
            should_quit: false,
        }
    }

    pub fn total_links(&self) -> usize {
        self.outgoing_links.len() + self.backlinks.len()
    }

    pub fn get_selected_note_id(&self) -> Option<&NoteId> {
        let total = self.total_links();
        if total == 0 || self.selected_link >= total {
            return None;
        }

        if self.selected_link < self.outgoing_links.len() {
            Some(&self.outgoing_links[self.selected_link].0)
        } else {
            let backlink_idx = self.selected_link - self.outgoing_links.len();
            self.backlinks.get(backlink_idx).map(|(id, _)| id)
        }
    }

    pub fn move_selection_down(&mut self) {
        let total = self.total_links();
        if total > 0 {
            self.selected_link = (self.selected_link + 1) % total;
        }
    }

    pub fn move_selection_up(&mut self) {
        let total = self.total_links();
        if total > 0 {
            self.selected_link = if self.selected_link == 0 {
                total - 1
            } else {
                self.selected_link - 1
            };
        }
    }

    pub fn toggle_view(&mut self) {
        self.view_mode = match self.view_mode {
            ViewMode::Content => ViewMode::Links,
            ViewMode::Links => ViewMode::Content,
        };
    }

    pub fn go_back(&mut self) -> bool {
        if self.history_position > 0 {
            self.history_position -= 1;
            self.current_note_id = self.history[self.history_position].clone();
            true
        } else {
            false
        }
    }

    pub fn navigate_to(&mut self, note_id: NoteId) {
        // Truncate history if we're not at the end
        self.history.truncate(self.history_position + 1);

        // Add new note to history
        self.history.push(note_id.clone());
        self.history_position = self.history.len() - 1;
        self.current_note_id = note_id;

        // Reset selection and scroll
        self.selected_link = 0;
        self.content_scroll = 0;
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
