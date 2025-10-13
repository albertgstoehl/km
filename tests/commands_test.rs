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
