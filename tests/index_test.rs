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
