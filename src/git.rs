use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

pub fn commit(repo_path: &Path, file: &str, message: &str) -> Result<()> {
    Command::new("git")
        .args(&["add", file])
        .current_dir(repo_path)
        .output()
        .context("Failed to git add")?;

    let output = Command::new("git")
        .args(&["commit", "-m", message])
        .current_dir(repo_path)
        .output()
        .context("Failed to git commit")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git commit failed: {}", stderr);
    }

    Ok(())
}

pub fn sync(repo_path: &Path) -> Result<()> {
    // Pull with rebase
    let output = Command::new("git")
        .args(&["pull", "--rebase"])
        .current_dir(repo_path)
        .output()
        .context("Failed to git pull")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git pull failed: {}", stderr);
    }

    // Push
    let output = Command::new("git")
        .args(&["push"])
        .current_dir(repo_path)
        .output()
        .context("Failed to git push")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git push failed: {}", stderr);
    }

    Ok(())
}
