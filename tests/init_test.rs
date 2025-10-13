use std::fs;
use std::env;
use tempfile::TempDir;
use km::config::Config;

#[test]
fn test_init_creates_new_repo() {
    let temp = TempDir::new().unwrap();
    env::set_var("HOME", temp.path().to_str().unwrap());

    let notes_path = temp.path().join("test-notes");

    // Mock stdin with: notes_path, "new"
    // This test will be manual/integration - just test the config creation
    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.save_config_file().unwrap();

    // Verify config file was created
    let config_file = temp.path().join(".config/km/config.toml");
    assert!(config_file.exists());

    // Verify we can load it back
    let loaded = Config::from_config_file().unwrap();
    assert_eq!(loaded.notes_path, notes_path);
}
