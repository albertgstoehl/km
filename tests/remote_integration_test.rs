use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;
use km::config::Config;

#[test]
fn test_full_remote_workflow() {
    // Setup: Initialize km
    let temp = TempDir::new().unwrap();
    let notes_path = temp.path().join("notes");
    fs::create_dir(&notes_path).unwrap();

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

    // Set HOME before saving config so it saves to the right location
    std::env::set_var("HOME", temp.path());
    config.save_config_file().unwrap();

    // Step 1: Create note without remote (should work)
    std::env::set_var("EDITOR", "true");

    let result = km::commands::new::execute(Some("First Note".to_string()), true);
    assert!(result.is_ok(), "Should create note without remote");

    // Step 2: Setup remote
    let remote_temp = TempDir::new().unwrap();
    let remote_path = remote_temp.path().join("remote.git");

    Command::new("git")
        .args(["init", "--bare"])
        .arg(&remote_path)
        .output()
        .unwrap();

    let result = km::commands::remote::execute_add(remote_path.to_str().unwrap().to_string());
    assert!(result.is_ok(), "Should add remote");

    // Step 3: Sync should now push
    let result = km::commands::sync::execute();
    assert!(result.is_ok(), "Should sync successfully");

    // Verify pushed to remote
    let output = Command::new("git")
        .args(["ls-remote", "origin", "HEAD"])
        .current_dir(&notes_path)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(!output.stdout.is_empty(), "Should have commits in remote");

    // Wait 1 second to ensure unique timestamp ID
    thread::sleep(Duration::from_secs(1));

    // Step 4: Create another note and auto-sync
    let result = km::commands::new::execute(Some("Second Note".to_string()), true);
    assert!(result.is_ok(), "Should create and sync second note");
}
