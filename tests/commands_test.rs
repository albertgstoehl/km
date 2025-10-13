use std::fs;
use std::env;
use tempfile::TempDir;
use km::config::Config;
use km::commands;

#[test]
fn test_new_command_creates_note() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    // Initialize git repo
    std::process::Command::new("git")
        .args(&["init"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(&["config", "user.email", "test@test.com"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    std::process::Command::new("git")
        .args(&["config", "user.name", "Test"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    env::set_var("KM_NOTES_PATH", notes_path.to_str().unwrap());
    env::set_var("EDITOR", "true"); // Use 'true' command as no-op editor

    let result = commands::new::execute(Some("Test Note".to_string()), false);
    assert!(result.is_ok());

    // Verify note file was created
    let files: Vec<_> = fs::read_dir(&notes_path)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();

    assert_eq!(files.len(), 1);
}

#[test]
fn test_find_command_searches_content() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    // Create test notes
    fs::write(notes_path.join("20251013143022.md"), "# Luhmann\n\nDiscusses branching system").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Schmidt\n\nAnalyzes card index").unwrap();
    fs::write(notes_path.join("20251013143200.md"), "# Note\n\nMentions Luhmann's approach").unwrap();

    // Build index
    let mut index = km::index::Index::init(&config).unwrap();
    let scanner = km::scanner::Scanner::new(&config);
    scanner.rebuild_index(&mut index).unwrap();

    // Search
    let results = index.search("Luhmann").unwrap();

    assert_eq!(results.len(), 2);
    assert!(results.iter().any(|r| r.id == "20251013143022"));
    assert!(results.iter().any(|r| r.id == "20251013143200"));
}

#[test]
fn test_ls_command_lists_recent() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    // Create test notes
    fs::write(notes_path.join("20251013143000.md"), "# Old Note").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Middle Note").unwrap();
    fs::write(notes_path.join("20251013143200.md"), "# Recent Note").unwrap();

    let mut index = km::index::Index::init(&config).unwrap();
    let scanner = km::scanner::Scanner::new(&config);
    scanner.rebuild_index(&mut index).unwrap();

    let notes = index.list_recent(2).unwrap();

    assert_eq!(notes.len(), 2);
    assert_eq!(notes[0].0, "20251013143200"); // Most recent first
    assert_eq!(notes[1].0, "20251013143100");
}

#[test]
fn test_show_command_fuzzy_matching() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    // Create test notes
    fs::write(notes_path.join("20251013143000.md"), "# Exact Match Note").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Prefix Test").unwrap();
    fs::write(notes_path.join("20251013143200.md"), "# Content contains 'fuzzy'").unwrap();

    let mut index = km::index::Index::init(&config).unwrap();
    let scanner = km::scanner::Scanner::new(&config);
    scanner.rebuild_index(&mut index).unwrap();

    // Test exact match
    let result = km::matcher::find_note(&index, "20251013143000").unwrap();
    assert_eq!(result, "20251013143000");

    // Test prefix match
    let result = km::matcher::find_note(&index, "202510131431").unwrap();
    assert_eq!(result, "20251013143100");

    // Test content search fallback
    let result = km::matcher::find_note(&index, "fuzzy").unwrap();
    assert_eq!(result, "20251013143200");

    // Test no match
    let result = km::matcher::find_note(&index, "nonexistent");
    assert!(result.is_err());
}
