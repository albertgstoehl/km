/// Integration tests for the graph TUI functionality
/// These tests verify that the graph command can be initialized correctly

#[cfg(test)]
mod tests {
    use km::config::Config;
    use km::index::Index;
    use km::graph::state::GraphApp;

    #[test]
    fn test_graph_app_initialization() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        // Test that we can get recent notes
        let recent = index.list_recent(1).expect("Failed to list recent notes");

        if !recent.is_empty() {
            let note_id = &recent[0].0;

            // Test that we can create a GraphApp
            let app = GraphApp::new(note_id.clone());

            assert_eq!(app.current_note_id, *note_id);
            assert_eq!(app.history.len(), 1);
            assert_eq!(app.history[0], *note_id);
        }
    }

    #[test]
    fn test_load_note_data_from_index() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        let recent = index.list_recent(1).expect("Failed to list recent notes");

        if !recent.is_empty() {
            let note_id = &recent[0].0;

            // Test that we can load note content
            let content = index.get_note(note_id).expect("Failed to get note");
            assert!(content.is_some(), "Note content should exist");

            // Test that we can load outgoing links
            let outgoing = index.get_outgoing_links(note_id).expect("Failed to get outgoing links");
            // This may be empty if the note has no links

            // Test that we can load backlinks
            let backlinks = index.get_backlinks(note_id).expect("Failed to get backlinks");
            // This may be empty if no other notes link to this one

            println!("Note ID: {}", note_id);
            println!("Content length: {}", content.unwrap().len());
            println!("Outgoing links: {}", outgoing.len());
            println!("Backlinks: {}", backlinks.len());
        }
    }

    #[test]
    fn test_state_transitions() {
        use km::graph::state::{ViewMode};

        let mut app = GraphApp::new("test-note-id".to_string());

        // Test initial state
        assert_eq!(app.view_mode, ViewMode::Content);
        assert_eq!(app.selected_link, 0);
        assert_eq!(app.content_scroll, 0);
        assert!(!app.should_quit);

        // Test view toggle
        app.toggle_view();
        assert_eq!(app.view_mode, ViewMode::Links);

        // Test with some links
        app.outgoing_links = vec![
            ("link1".to_string(), "Link 1 Title".to_string()),
            ("link2".to_string(), "Link 2 Title".to_string()),
        ];
        app.backlinks = vec![
            ("backlink1".to_string(), "Backlink 1 Title".to_string()),
        ];

        // Test selection movement
        assert_eq!(app.selected_link, 0);
        app.move_selection_down();
        assert_eq!(app.selected_link, 1);
        app.move_selection_down();
        assert_eq!(app.selected_link, 2); // Should be on the backlink

        // Test getting selected note ID
        let selected = app.get_selected_note_id();
        assert_eq!(selected, Some(&"backlink1".to_string()));

        // Test navigation
        app.navigate_to("new-note".to_string());
        assert_eq!(app.current_note_id, "new-note");
        assert_eq!(app.selected_link, 0); // Should reset
        assert_eq!(app.content_scroll, 0); // Should reset
        assert_eq!(app.history.len(), 2);

        // Test back navigation
        let went_back = app.go_back();
        assert!(went_back);
        assert_eq!(app.current_note_id, "test-note-id");

        // Test quit
        app.quit();
        assert!(app.should_quit);
    }
}
