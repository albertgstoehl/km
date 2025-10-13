use km::scanner::Scanner;
use km::config::Config;
use km::index::Index;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_scanner_finds_markdown_files() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    // Create test notes
    fs::write(notes_path.join("20251013143022.md"), "# Note 1").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Note 2").unwrap();
    fs::write(notes_path.join("README.md"), "# Ignore this").unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    let scanner = Scanner::new(&config);

    let files = scanner.scan_notes().unwrap();

    // Should only find timestamp-named files
    assert_eq!(files.len(), 2);
}

#[test]
fn test_scanner_rebuilds_index() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    fs::write(notes_path.join("20251013143022.md"), "# Note 1\n\nContent here").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Note 2\n\nLinks [[20251013143022]]").unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    let mut index = Index::init(&config).unwrap();
    let scanner = Scanner::new(&config);

    scanner.rebuild_index(&mut index).unwrap();

    assert_eq!(index.count_notes().unwrap(), 2);

    let links = index.get_links_from("20251013143100").unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0], "20251013143022");
}
