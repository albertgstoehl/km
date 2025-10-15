use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use crate::{config, git, prompt};

pub fn execute() -> Result<()> {
    // Check if already initialized
    if config::Config::from_config_file().is_ok() {
        anyhow::bail!("km is already initialized. Config exists at ~/.config/km/config.toml");
    }

    // Check git is installed
    git::check_git_installed()
        .context("git must be installed to use km")?;

    // Prompt for notes path
    let default_path = "~/notes";
    let notes_path = prompt::prompt_user(
        "Where should notes be stored?",
        Some(default_path)
    )?;
    let notes_path = prompt::expand_tilde(&notes_path);

    // Prompt for new or clone
    let choice = prompt::prompt_choice(
        "Create new repository or clone existing?",
        &["new", "clone"]
    )?;

    match choice.as_str() {
        "new" => create_new_repo(&notes_path)?,
        "clone" => clone_repo(&notes_path)?,
        _ => unreachable!(),
    }

    // Save config
    let config = config::Config::new(&notes_path)?;
    config.save_config_file()?;

    println!("✓ Configuration saved");
    println!("Ready! Try: km new \"My first note\"");
    println!("\nOptional: Add a git remote to enable sync:");
    println!("  km remote add <url>");

    Ok(())
}

fn create_new_repo(notes_path: &str) -> Result<()> {
    let path = Path::new(notes_path);

    // Create directory if doesn't exist
    fs::create_dir_all(path)
        .context("Failed to create notes directory")?;
    println!("✓ Notes directory created: {}", notes_path);

    // Initialize git
    git::init(path)?;
    println!("✓ Git repository initialized");

    // Check/set git user config
    if !git::check_git_user_config(path)? {
        let name = prompt::prompt_user("Git user name for commits", None)?;
        let email = prompt::prompt_user("Git user email for commits", None)?;
        git::set_git_user_config(path, &name, &email)?;
        println!("✓ Git user configured");
    }

    // Create .gitignore for km cache and temp files
    let gitignore_content = "# km local index and cache
.km/
.fastembed_cache/

# Editor temp files
*.swp
*.swo
*~
.*.sw?
";
    fs::write(path.join(".gitignore"), gitignore_content)?;
    println!("✓ .gitignore created");

    // Create initial commit so the repository is not "unborn"
    fs::write(path.join(".gitkeep"), "")?;
    git::commit_multiple(path, &[".gitignore", ".gitkeep"], "Initial commit")?;
    println!("✓ Initial commit created");

    Ok(())
}

fn clone_repo(notes_path: &str) -> Result<()> {
    let path = Path::new(notes_path);

    // Check if directory exists and is not empty
    if path.exists() {
        let is_empty = path.read_dir()
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);

        if !is_empty {
            anyhow::bail!(
                "Directory {} already exists and is not empty. \
                Please either:\n  \
                1. Remove the directory: rm -rf {}\n  \
                2. Choose a different path\n  \
                3. Use 'new' instead if you want to keep existing files",
                notes_path, notes_path
            );
        }
    }

    let url = prompt::prompt_user("Enter repository URL", None)?;

    git::clone(&url, notes_path)?;
    println!("✓ Repository cloned to: {}", notes_path);

    // Set up credential storage for HTTPS URLs
    if url.starts_with("https://") {
        use std::process::Command;
        let _ = Command::new("git")
            .args(["config", "--global", "credential.helper", "store"])
            .output();
        println!("✓ Git credential storage enabled (credentials will be saved after first use)");
        println!("  Note: You'll be prompted for credentials on first sync");
    }

    // Set up branch tracking
    use std::process::Command;
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(path)
        .output()?;

    if output.status.success() {
        let current_branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let _ = Command::new("git")
            .args(["branch", &format!("--set-upstream-to=origin/{}", current_branch), &current_branch])
            .current_dir(path)
            .output();
    }

    Ok(())
}
