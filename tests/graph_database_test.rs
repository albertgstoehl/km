/// Integration tests for graph link queries with real markdown parsing

mod helpers;
use helpers::graph_fixture::GraphFixture;

#[test]
fn test_outgoing_links_integration() {
    let fixture = GraphFixture::new()
        .with_note("20251013231300", "# Hub Note\n\nThis links to [[20251013231209]] and [[20251013220154]]")
        .with_note("20251013231209", "# Target 1")
        .with_note("20251013220154", "# Target 2")
        .build();

    let outgoing = fixture.index().get_outgoing_links("20251013231300")
        .expect("Failed to get outgoing links");

    assert_eq!(outgoing.len(), 2, "Should have 2 outgoing links");

    let link_ids: Vec<&str> = outgoing.iter().map(|(id, _)| id.as_str()).collect();
    assert!(link_ids.contains(&"20251013231209"), "Should link to 20251013231209");
    assert!(link_ids.contains(&"20251013220154"), "Should link to 20251013220154");
}

#[test]
fn test_backlinks_integration() {
    let fixture = GraphFixture::new()
        .with_note("20251013231300", "# Source\n\nLinks to [[20251013231209]]")
        .with_note("20251013231209", "# Target")
        .build();

    let backlinks = fixture.index().get_backlinks("20251013231209")
        .expect("Failed to get backlinks");

    assert_eq!(backlinks.len(), 1, "Should have 1 backlink");
    assert_eq!(backlinks[0].0, "20251013231300", "Backlink should be from 20251013231300");
}

#[test]
fn test_multiple_backlinks() {
    let fixture = GraphFixture::new()
        .with_note("20251013220154", "# Popular Note")
        .with_note("20251013231300", "# Source 1\n\nLinks to [[20251013220154]]")
        .with_note("20251013231400", "# Source 2\n\nAlso links to [[20251013220154]]")
        .build();

    let backlinks = fixture.index().get_backlinks("20251013220154")
        .expect("Failed to get backlinks");

    assert_eq!(backlinks.len(), 2, "Should have 2 backlinks");

    let ids: Vec<&str> = backlinks.iter().map(|(id, _)| id.as_str()).collect();
    assert!(ids.contains(&"20251013231300"));
    assert!(ids.contains(&"20251013231400"));
}

#[test]
fn test_note_with_no_links() {
    let fixture = GraphFixture::new()
        .with_note("20251013215905", "# Isolated Note\n\nNo links here")
        .with_note("20251013231209", "# Another Note\n\nLinks to [[20251013215905]]")
        .build();

    let outgoing = fixture.index().get_outgoing_links("20251013215905")
        .expect("Failed to get outgoing links");
    assert_eq!(outgoing.len(), 0, "Should have no outgoing links");

    let backlinks = fixture.index().get_backlinks("20251013215905")
        .expect("Failed to get backlinks");
    assert_eq!(backlinks.len(), 1, "Should have 1 backlink from 20251013231209");
}

#[test]
fn test_link_titles_extracted() {
    let fixture = GraphFixture::new()
        .with_note("20251013231300", "# Hub\n\nLinks to [[20251013231209]] and [[20251013220154]]")
        .with_note("20251013231209", "# First Target Note with a long title that should be truncated at 100 characters to avoid overwhelming the UI")
        .with_note("20251013220154", "# Second Target")
        .build();

    let outgoing = fixture.index().get_outgoing_links("20251013231300")
        .expect("Failed to get outgoing links");

    // Verify titles are extracted (first 100 chars of content)
    for (note_id, title) in &outgoing {
        assert!(!title.is_empty(), "Title should not be empty for {}", note_id);
        assert!(title.len() <= 100, "Title should be max 100 chars for {}", note_id);
    }
}

#[test]
fn test_links_in_lists() {
    let fixture = GraphFixture::new()
        .with_note("20251013231300", "# Note\n\n- Item [[20251013231209]]\n- Item [[20251013220154]]")
        .with_note("20251013231209", "# Target 1")
        .with_note("20251013220154", "# Target 2")
        .build();

    let outgoing = fixture.index().get_outgoing_links("20251013231300")
        .expect("Failed to get outgoing links");

    assert_eq!(outgoing.len(), 2, "Should extract links from list items");
}
