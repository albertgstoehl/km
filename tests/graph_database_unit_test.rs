use km::config::Config;
use km::index::Index;
use rusqlite::params;
use tempfile::TempDir;

fn create_test_index() -> (Index, TempDir) {
    let temp_dir = TempDir::new().unwrap();
    let notes_path = temp_dir.path().join("notes");
    std::fs::create_dir_all(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    let index = Index::init(&config).unwrap();
    (index, temp_dir)
}

#[test]
fn test_get_outgoing_links_query() {
    let (index, _temp_dir) = create_test_index();

    // Directly insert notes and links (bypass markdown parsing)
    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note1", "# Note 1 content"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note2", "# Note 2 content"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note3", "# Note 3 content"],
    ).unwrap();

    // Insert links directly
    index.conn.execute(
        "INSERT INTO links (from_id, to_id) VALUES (?, ?)",
        params!["note1", "note2"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO links (from_id, to_id) VALUES (?, ?)",
        params!["note1", "note3"],
    ).unwrap();

    // Test query
    let links = index.get_outgoing_links("note1").unwrap();

    assert_eq!(links.len(), 2);
    assert!(links.iter().any(|(id, _)| id == "note2"));
    assert!(links.iter().any(|(id, _)| id == "note3"));

    // Verify titles are extracted
    for (_, title) in &links {
        assert!(!title.is_empty());
        assert!(title.starts_with("# Note"));
    }
}

#[test]
fn test_get_backlinks_query() {
    let (index, _temp_dir) = create_test_index();

    // Insert notes
    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note1", "# Note 1"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note2", "# Note 2"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["note3", "# Note 3"],
    ).unwrap();

    // note2 and note3 both link to note1
    index.conn.execute(
        "INSERT INTO links (from_id, to_id) VALUES (?, ?)",
        params!["note2", "note1"],
    ).unwrap();

    index.conn.execute(
        "INSERT INTO links (from_id, to_id) VALUES (?, ?)",
        params!["note3", "note1"],
    ).unwrap();

    // Test backlinks query
    let backlinks = index.get_backlinks("note1").unwrap();

    assert_eq!(backlinks.len(), 2);
    assert!(backlinks.iter().any(|(id, _)| id == "note2"));
    assert!(backlinks.iter().any(|(id, _)| id == "note3"));
}

#[test]
fn test_query_with_no_links() {
    let (index, _temp_dir) = create_test_index();

    // Insert note with no links
    index.conn.execute(
        "INSERT INTO notes (id, content, created_at, modified_at, file_mtime) VALUES (?, ?, 0, 0, 0)",
        params!["lonely_note", "# Lonely Note"],
    ).unwrap();

    // Should return empty vectors
    let outgoing = index.get_outgoing_links("lonely_note").unwrap();
    assert_eq!(outgoing.len(), 0);

    let backlinks = index.get_backlinks("lonely_note").unwrap();
    assert_eq!(backlinks.len(), 0);
}
