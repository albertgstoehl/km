use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;
use km::config::Config;

fn setup_test_repo() -> (TempDir, Config) {
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

    // Initialize git repo
    Command::new("git")
        .args(["init"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    Command::new("git")
        .args(["config", "user.email", "test@test.com"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    Command::new("git")
        .args(["config", "user.name", "Test"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    let config = Config::new(notes_path.to_str().unwrap()).unwrap();
    config.ensure_directories().unwrap();
    config.save_config_file().unwrap();

    (temp, config)
}

#[test]
fn test_remote_add_creates_origin() {
    let (_temp, config) = setup_test_repo();
    let notes_path = &config.notes_path;

    // Add remote
    let result = km::commands::remote::execute_add("git@example.com:user/repo.git".to_string());
    assert!(result.is_ok());

    // Verify remote was added
    let output = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(notes_path)
        .output()
        .unwrap();

    assert!(output.status.success());
    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    assert_eq!(url, "git@example.com:user/repo.git");
}

#[test]
fn test_remote_add_fails_if_exists() {
    let (_temp, config) = setup_test_repo();
    let notes_path = &config.notes_path;

    // Add remote first time
    Command::new("git")
        .args(["remote", "add", "origin", "git@example.com:first/repo.git"])
        .current_dir(notes_path)
        .output()
        .unwrap();

    // Try to add again
    let result = km::commands::remote::execute_add("git@example.com:second/repo.git".to_string());

    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("already exists"));
    assert!(err_msg.contains("git@example.com:first/repo.git"));
}

#[test]
fn test_sync_warns_without_remote() {
    let (_temp, _config) = setup_test_repo();

    // Sync without remote should not fail, but should warn
    let result = km::commands::sync::execute();

    // Should succeed (not fail)
    assert!(result.is_ok());
}

#[test]
fn test_sync_works_with_remote() {
    let (_temp, config) = setup_test_repo();
    let notes_path = &config.notes_path;

    // Create a bare repo to use as remote
    let remote_temp = TempDir::new().unwrap();
    let remote_path = remote_temp.path().join("remote.git");

    Command::new("git")
        .args(["init", "--bare"])
        .arg(&remote_path)
        .output()
        .unwrap();

    // Add remote
    Command::new("git")
        .args(["remote", "add", "origin", remote_path.to_str().unwrap()])
        .current_dir(notes_path)
        .output()
        .unwrap();

    // Create an initial commit
    fs::write(
        Path::new(notes_path).join("test.md"),
        "# Test\n"
    ).unwrap();

    Command::new("git")
        .args(["add", "test.md"])
        .current_dir(notes_path)
        .output()
        .unwrap();

    Command::new("git")
        .args(["commit", "-m", "Initial commit"])
        .current_dir(notes_path)
        .output()
        .unwrap();

    // Sync should work
    let result = km::git::sync(Path::new(notes_path));
    assert!(result.is_ok());

    // Verify pushed to remote
    let output = Command::new("git")
        .args(["ls-remote", "origin", "HEAD"])
        .current_dir(notes_path)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(!output.stdout.is_empty(), "Should have pushed to remote");
}

#[test]
fn test_new_command_works_without_remote() {
    let (_temp, config) = setup_test_repo();

    // Set HOME to temp dir so config file can be saved there
    let home = config.notes_path.parent().unwrap();
    std::env::set_var("HOME", home);

    // Save the config file so new command can find it
    config.save_config_file().unwrap();

    std::env::set_var("EDITOR", "true");

    // Should not fail even without remote
    let result = km::commands::new::execute(Some("Test Note".to_string()), true);
    assert!(result.is_ok());

    // Note should be created
    let notes = fs::read_dir(&config.notes_path)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"))
        .count();

    assert_eq!(notes, 1);
}
