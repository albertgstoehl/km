use std::fs;
use std::env;
use std::path::Path;
use tempfile::TempDir;
use km::config::Config;
use km::commands;

fn setup_test_config(notes_path: &Path) {
    let home = notes_path.parent().unwrap();
    env::set_var("HOME", home.to_str().unwrap());

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.save_config_file().unwrap();
}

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

    setup_test_config(&notes_path);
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

#[test]
fn test_add_command_imports_file() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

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

    // Create source file to import
    let source_file = temp.path().join("import_me.md");
    fs::write(&source_file, "# Imported Note\n\nThis is an imported note.").unwrap();

    setup_test_config(&notes_path);

    // Import the file
    let result = commands::add::execute(source_file.to_str().unwrap(), false);
    assert!(result.is_ok());

    // Verify note was imported with timestamp ID
    let files: Vec<_> = fs::read_dir(&notes_path)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();

    assert_eq!(files.len(), 1);
    let imported_file = &files[0];
    let filename = imported_file.file_name();
    let filename_str = filename.to_str().unwrap();

    // Check it's a timestamp-based filename
    assert!(filename_str.len() == "YYYYMMDDHHMMSS.md".len());
    assert!(filename_str.ends_with(".md"));

    // Verify content was copied
    let content = fs::read_to_string(imported_file.path()).unwrap();
    assert_eq!(content, "# Imported Note\n\nThis is an imported note.");
}

#[test]
fn test_lit_command_creates_literature_note() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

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

    // Create existing notes to link to
    fs::write(notes_path.join("20251013143000.md"), "# Note A").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Note B").unwrap();

    let mut index = km::index::Index::init(&config).unwrap();
    let scanner = km::scanner::Scanner::new(&config);
    scanner.rebuild_index(&mut index).unwrap();

    setup_test_config(&notes_path);
    env::set_var("EDITOR", "true"); // Use 'true' command as no-op editor

    // Create literature note linked to existing note
    let result = commands::lit::execute(
        "Test Author",
        Some("Test Title"),
        Some("20251013143000"),  // Link to Note A
        false
    );
    assert!(result.is_ok());

    // Verify literature note was created
    let files: Vec<_> = fs::read_dir(&notes_path)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let filename = e.file_name();
            let name = filename.to_str().unwrap();
            name.ends_with(".md") && name != "20251013143000.md" && name != "20251013143100.md"
        })
        .collect();

    assert_eq!(files.len(), 1);

    // Verify content includes author, title, and link
    let lit_note = &files[0];
    let content = fs::read_to_string(lit_note.path()).unwrap();
    assert!(content.contains("Test Author"));
    assert!(content.contains("Test Title"));
    assert!(content.contains("[[20251013143000]]"));
}

#[test]
fn test_reindex_command_rebuilds_index() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    // Create test notes
    fs::write(notes_path.join("20251013143000.md"), "# Note A").unwrap();
    fs::write(notes_path.join("20251013143100.md"), "# Note B").unwrap();

    setup_test_config(&notes_path);

    // Reindex should succeed
    let result = commands::reindex::execute();
    assert!(result.is_ok());

    // Verify index was rebuilt
    let index = km::index::Index::init(&config).unwrap();
    assert_eq!(index.count_notes().unwrap(), 2);
}

#[test]
fn test_sync_command_executes() {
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

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    setup_test_config(&notes_path);

    // Sync will fail (no remote), but shouldn't panic
    let result = commands::sync::execute();
    // We don't assert success here since there's no remote configured
    // Just verify it doesn't panic
    let _ = result;
}
