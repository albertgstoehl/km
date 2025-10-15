use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

pub fn check_git_installed() -> Result<()> {
    let output = Command::new("git")
        .arg("--version")
        .output();

    match output {
        Ok(out) if out.status.success() => Ok(()),
        _ => anyhow::bail!("git is not installed or not in PATH"),
    }
}

pub fn commit(repo_path: &Path, file: &str, message: &str) -> Result<()> {
    Command::new("git")
        .args(["add", file])
        .current_dir(repo_path)
        .output()
        .context("Failed to git add")?;

    let output = Command::new("git")
        .args(["commit", "-m", message])
        .current_dir(repo_path)
        .output()
        .context("Failed to git commit")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git commit failed: {}", stderr);
    }

    Ok(())
}

pub fn commit_multiple(repo_path: &Path, files: &[&str], message: &str) -> Result<()> {
    for file in files {
        Command::new("git")
            .args(["add", file])
            .current_dir(repo_path)
            .output()
            .context("Failed to git add")?;
    }

    let output = Command::new("git")
        .args(["commit", "-m", message])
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
    // Check if origin remote exists
    let remote_check = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(repo_path)
        .output()
        .context("Failed to check for remote")?;

    if !remote_check.status.success() {
        // No remote configured - warn and return early
        eprintln!("Warning: No remote configured. Notes committed locally.");
        eprintln!("To enable sync, run: km remote add <url>");
        return Ok(());
    }

    // Check if remote branch exists by trying to fetch
    let _fetch_output = Command::new("git")
        .args(["fetch"])
        .current_dir(repo_path)
        .output()
        .context("Failed to git fetch")?;

    // Get current branch name
    let branch_output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(repo_path)
        .output()
        .context("Failed to get current branch")?;

    let current_branch = String::from_utf8_lossy(&branch_output.stdout).trim().to_string();

    // Check if remote branch exists
    let remote_check = Command::new("git")
        .args(["rev-parse", &format!("origin/{}", current_branch)])
        .current_dir(repo_path)
        .output();

    let remote_exists = remote_check.map(|o| o.status.success()).unwrap_or(false);

    if remote_exists {
        // Pull with rebase if remote branch exists
        let output = Command::new("git")
            .args(["pull", "--rebase"])
            .current_dir(repo_path)
            .output()
            .context("Failed to git pull")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Git pull failed: {}", stderr);
        }
    }

    // Push (with -u flag if remote branch doesn't exist yet)
    let push_args = if remote_exists {
        vec!["push"]
    } else {
        vec!["push", "-u", "origin", &current_branch]
    };

    let output = Command::new("git")
        .args(&push_args)
        .current_dir(repo_path)
        .output()
        .context("Failed to git push")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git push failed: {}", stderr);
    }

    Ok(())
}

pub fn check_git_user_config(repo_path: &Path) -> Result<bool> {
    let output = Command::new("git")
        .args(["config", "user.name"])
        .current_dir(repo_path)
        .output()?;

    Ok(output.status.success() && !output.stdout.is_empty())
}

pub fn set_git_user_config(repo_path: &Path, name: &str, email: &str) -> Result<()> {
    Command::new("git")
        .args(["config", "user.name", name])
        .current_dir(repo_path)
        .output()?;

    Command::new("git")
        .args(["config", "user.email", email])
        .current_dir(repo_path)
        .output()?;

    Ok(())
}

pub fn init(repo_path: &Path) -> Result<()> {
    let output = Command::new("git")
        .arg("init")
        .current_dir(repo_path)
        .output()
        .context("Failed to run git init")?;

    if !output.status.success() {
        anyhow::bail!("git init failed: {}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(())
}

pub fn clone(url: &str, dest_path: &str) -> Result<()> {
    let output = Command::new("git")
        .args(["clone", url, dest_path])
        .output()
        .context("Failed to run git clone")?;

    if !output.status.success() {
        anyhow::bail!("git clone failed: {}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(())
}
