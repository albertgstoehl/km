use km::index::Index;
use km::config::Config;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_index_init_creates_tables() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    let index = Index::init(&config).unwrap();

    // Should be able to query empty tables
    let count = index.count_notes().unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_index_add_note() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    let mut index = Index::init(&config).unwrap();

    index.add_note("20251013143022", "# Test Note\n\nSome content").unwrap();

    let count = index.count_notes().unwrap();
    assert_eq!(count, 1);
}

#[test]
fn test_extract_links_from_content() {
    use km::index::extract_links;

    let content = "# Test\n\nThis links to [[20251013140000]] and [[20251013141500]].\n\nAnother [[20251013140000]].";
    let links = extract_links(content);

    // Should deduplicate
    assert_eq!(links.len(), 2);
    assert!(links.contains(&"20251013140000".to_string()));
    assert!(links.contains(&"20251013141500".to_string()));
}

#[test]
fn test_index_stores_links() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    let mut index = Index::init(&config).unwrap();

    index.add_note("20251013143022", "Links to [[20251013140000]]").unwrap();

    let links = index.get_links_from("20251013143022").unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0], "20251013140000");
}
