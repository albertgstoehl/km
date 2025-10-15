use std::fs;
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
