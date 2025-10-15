use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;
use crate::config;

pub fn execute_add(url: String) -> Result<()> {
    let config = config::Config::from_config_file()
        .context("km not initialized. Run: km init")?;

    let notes_path = Path::new(&config.notes_path);

    // Check if origin remote already exists
    let check_output = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(notes_path)
        .output()
        .context("Failed to check existing remote")?;

    if check_output.status.success() {
        let existing_url = String::from_utf8_lossy(&check_output.stdout).trim().to_string();
        anyhow::bail!(
            "Remote 'origin' already exists with URL: {}\n\
            To change it, run:\n  \
            git -C {} remote set-url origin {}",
            existing_url,
            config.notes_path.display(),
            url
        );
    }

    // Add the remote
    let output = Command::new("git")
        .args(["remote", "add", "origin", &url])
        .current_dir(notes_path)
        .output()
        .context("Failed to add remote")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to add remote: {}", stderr);
    }

    // Get current branch
    let branch_output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(notes_path)
        .output()
        .context("Failed to get current branch")?;

    let current_branch = String::from_utf8_lossy(&branch_output.stdout).trim().to_string();

    // Set up branch tracking
    let _tracking = Command::new("git")
        .args(["branch", &format!("--set-upstream-to=origin/{}", current_branch), &current_branch])
        .current_dir(notes_path)
        .output();

    println!("✓ Remote 'origin' added: {}", url);
    println!("✓ Branch tracking configured");
    println!("\nReady to sync! Try: km sync");

    Ok(())
}
