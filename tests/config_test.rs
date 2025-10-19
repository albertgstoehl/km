use km::config::Config;
use tempfile::TempDir;
use std::fs;
use std::env;
use serial_test::serial;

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

#[serial]
#[test]
fn test_config_from_file() {
    let temp = TempDir::new().unwrap();
    let config_dir = temp.path().join(".config/km");
    fs::create_dir_all(&config_dir).unwrap();

    let config_file = config_dir.join("config.toml");
    fs::write(&config_file, r#"
notes_path = "/tmp/test-notes"
auto_sync = true
git_remote = "origin"
"#).unwrap();

    env::set_var("HOME", temp.path().to_str().unwrap());

    let config = Config::from_config_file().unwrap();
    assert_eq!(config.notes_path.to_str().unwrap(), "/tmp/test-notes");
    assert!(config.auto_sync);
}

#[serial]
#[test]
fn test_config_file_not_found() {
    let temp = TempDir::new().unwrap();
    env::set_var("HOME", temp.path().to_str().unwrap());

    let result = Config::from_config_file();
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("km not initialized"));
}
