use km::config::Config;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_config_default_paths() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();

    assert_eq!(config.notes_path, notes_path);
    assert_eq!(config.km_dir, notes_path.join(".km"));
    assert_eq!(config.index_db_path, notes_path.join(".km/index.db"));
    assert!(config.auto_sync);
}

#[test]
fn test_config_creates_km_directory() {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();

    assert!(config.km_dir.exists());
}
