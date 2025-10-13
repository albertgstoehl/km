/// Database integration tests for graph link queries

#[cfg(test)]
mod tests {
    use km::config::Config;
    use km::index::Index;

    #[test]
    fn test_outgoing_links_query() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        // Test note 20251013231300 which should have 2 outgoing links
        let outgoing = index.get_outgoing_links("20251013231300")
            .expect("Failed to get outgoing links");

        println!("Outgoing links from 20251013231300:");
        for (note_id, title) in &outgoing {
            println!("  {} -> {}", note_id, title);
        }

        assert_eq!(outgoing.len(), 2, "Should have 2 outgoing links");

        // Check that the links are correct
        let link_ids: Vec<&str> = outgoing.iter().map(|(id, _)| id.as_str()).collect();
        assert!(link_ids.contains(&"20251013231209"), "Should link to 20251013231209");
        assert!(link_ids.contains(&"20251013220154"), "Should link to 20251013220154");
    }

    #[test]
    fn test_backlinks_query() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        // Test note 20251013231209 which should have 1 backlink from 20251013231300
        let backlinks = index.get_backlinks("20251013231209")
            .expect("Failed to get backlinks");

        println!("Backlinks to 20251013231209:");
        for (note_id, title) in &backlinks {
            println!("  {} <- {}", note_id, title);
        }

        assert_eq!(backlinks.len(), 1, "Should have 1 backlink");
        assert_eq!(backlinks[0].0, "20251013231300", "Backlink should be from 20251013231300");
    }

    #[test]
    fn test_multiple_backlinks() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        // Test note 20251013220154 which should have 1 backlink from 20251013231300
        let backlinks = index.get_backlinks("20251013220154")
            .expect("Failed to get backlinks");

        println!("Backlinks to 20251013220154:");
        for (note_id, title) in &backlinks {
            println!("  {} <- {}", note_id, title);
        }

        assert_eq!(backlinks.len(), 1, "Should have 1 backlink");
    }

    #[test]
    fn test_note_with_no_links() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        // Test note 20251013215905 which has no outgoing links but may have backlinks
        let outgoing = index.get_outgoing_links("20251013215905")
            .expect("Failed to get outgoing links");

        println!("Outgoing links from 20251013215905: {}", outgoing.len());

        assert_eq!(outgoing.len(), 0, "Should have no outgoing links");

        let backlinks = index.get_backlinks("20251013215905")
            .expect("Failed to get backlinks");

        println!("Backlinks to 20251013215905: {}", backlinks.len());

        assert_eq!(backlinks.len(), 1, "Should have 1 backlink from 20251013231209");
    }

    #[test]
    fn test_link_titles_extracted() {
        let config = Config::from_config_file().expect("Failed to load config");
        let index = Index::init(&config).expect("Failed to initialize index");

        let outgoing = index.get_outgoing_links("20251013231300")
            .expect("Failed to get outgoing links");

        // Verify titles are extracted (first 100 chars of content)
        for (note_id, title) in &outgoing {
            assert!(!title.is_empty(), "Title should not be empty");
            assert!(title.len() <= 100, "Title should be max 100 chars");
            println!("Note {} has title: {}", note_id, title);
        }
    }
}
