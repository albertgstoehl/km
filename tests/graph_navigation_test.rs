#[cfg(test)]
mod tests {
    use km::graph::state::{GraphApp, ViewMode};

    #[test]
    fn test_new_graph_app() {
        let app = GraphApp::new("test-note".to_string());
        assert_eq!(app.current_note_id, "test-note");
        assert_eq!(app.view_mode, ViewMode::Content);
        assert_eq!(app.selected_link, 0);
        assert_eq!(app.content_scroll, 0);
        assert_eq!(app.history.len(), 1);
        assert_eq!(app.history_position, 0);
        assert!(!app.should_quit);
    }

    #[test]
    fn test_toggle_view() {
        let mut app = GraphApp::new("test-note".to_string());
        assert_eq!(app.view_mode, ViewMode::Content);

        app.toggle_view();
        assert_eq!(app.view_mode, ViewMode::Links);

        app.toggle_view();
        assert_eq!(app.view_mode, ViewMode::Content);
    }

    #[test]
    fn test_move_selection_down() {
        let mut app = GraphApp::new("test-note".to_string());
        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1".to_string()),
            ("link2".to_string(), "Link 2".to_string()),
            ("link3".to_string(), "Link 3".to_string()),
        ];

        assert_eq!(app.selected_link, 0);

        app.move_selection_down();
        assert_eq!(app.selected_link, 1);

        app.move_selection_down();
        assert_eq!(app.selected_link, 2);

        // Should wrap around
        app.move_selection_down();
        assert_eq!(app.selected_link, 0);
    }

    #[test]
    fn test_move_selection_up() {
        let mut app = GraphApp::new("test-note".to_string());
        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1".to_string()),
            ("link2".to_string(), "Link 2".to_string()),
            ("link3".to_string(), "Link 3".to_string()),
        ];

        assert_eq!(app.selected_link, 0);

        // Should wrap to end
        app.move_selection_up();
        assert_eq!(app.selected_link, 2);

        app.move_selection_up();
        assert_eq!(app.selected_link, 1);

        app.move_selection_up();
        assert_eq!(app.selected_link, 0);
    }

    #[test]
    fn test_get_selected_note_id_outgoing() {
        let mut app = GraphApp::new("test-note".to_string());
        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1".to_string()),
            ("link2".to_string(), "Link 2".to_string()),
        ];

        app.selected_link = 0;
        assert_eq!(app.get_selected_note_id(), Some(&"link1".to_string()));

        app.selected_link = 1;
        assert_eq!(app.get_selected_note_id(), Some(&"link2".to_string()));
    }

    #[test]
    fn test_get_selected_note_id_backlinks() {
        let mut app = GraphApp::new("test-note".to_string());
        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1".to_string()),
        ];
        app.backlinks = vec![
            ("backlink1".to_string(), "Backlink 1".to_string()),
            ("backlink2".to_string(), "Backlink 2".to_string()),
        ];

        app.selected_link = 1; // First backlink
        assert_eq!(app.get_selected_note_id(), Some(&"backlink1".to_string()));

        app.selected_link = 2; // Second backlink
        assert_eq!(app.get_selected_note_id(), Some(&"backlink2".to_string()));
    }

    #[test]
    fn test_get_selected_note_id_no_links() {
        let app = GraphApp::new("test-note".to_string());
        assert_eq!(app.get_selected_note_id(), None);
    }

    #[test]
    fn test_navigate_to() {
        let mut app = GraphApp::new("note1".to_string());
        assert_eq!(app.history.len(), 1);
        assert_eq!(app.history_position, 0);

        app.navigate_to("note2".to_string());
        assert_eq!(app.current_note_id, "note2");
        assert_eq!(app.history.len(), 2);
        assert_eq!(app.history_position, 1);
        assert_eq!(app.selected_link, 0);
        assert_eq!(app.content_scroll, 0);

        app.navigate_to("note3".to_string());
        assert_eq!(app.current_note_id, "note3");
        assert_eq!(app.history.len(), 3);
        assert_eq!(app.history_position, 2);
    }

    #[test]
    fn test_go_back() {
        let mut app = GraphApp::new("note1".to_string());
        app.navigate_to("note2".to_string());
        app.navigate_to("note3".to_string());

        assert_eq!(app.current_note_id, "note3");
        assert_eq!(app.history_position, 2);

        let result = app.go_back();
        assert!(result);
        assert_eq!(app.current_note_id, "note2");
        assert_eq!(app.history_position, 1);

        let result = app.go_back();
        assert!(result);
        assert_eq!(app.current_note_id, "note1");
        assert_eq!(app.history_position, 0);

        // Can't go back anymore
        let result = app.go_back();
        assert!(!result);
        assert_eq!(app.current_note_id, "note1");
        assert_eq!(app.history_position, 0);
    }

    #[test]
    fn test_navigate_after_back() {
        let mut app = GraphApp::new("note1".to_string());
        app.navigate_to("note2".to_string());
        app.navigate_to("note3".to_string());

        // Go back to note2
        app.go_back();
        assert_eq!(app.current_note_id, "note2");
        assert_eq!(app.history.len(), 3);

        // Navigate to a different note, should truncate history
        app.navigate_to("note4".to_string());
        assert_eq!(app.current_note_id, "note4");
        assert_eq!(app.history.len(), 3);
        assert_eq!(app.history[0], "note1");
        assert_eq!(app.history[1], "note2");
        assert_eq!(app.history[2], "note4");
    }

    #[test]
    fn test_quit() {
        let mut app = GraphApp::new("test-note".to_string());
        assert!(!app.should_quit);

        app.quit();
        assert!(app.should_quit);
    }

    #[test]
    fn test_total_links() {
        let mut app = GraphApp::new("test-note".to_string());
        assert_eq!(app.total_links(), 0);

        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1".to_string()),
            ("link2".to_string(), "Link 2".to_string()),
        ];
        assert_eq!(app.total_links(), 2);

        app.backlinks = vec![
            ("backlink1".to_string(), "Backlink 1".to_string()),
        ];
        assert_eq!(app.total_links(), 3);
    }
}
