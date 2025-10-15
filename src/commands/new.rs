use anyhow::{Context, Result};
use std::fs;
use std::process::Command;
use crate::{config, types, index, git};

pub fn execute(title: Option<String>, sync: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;
    config.ensure_git_initialized()?;

    let note_id = types::generate_timestamp_id();
    let filename = format!("{}.md", note_id);
    let filepath = config.notes_path.join(&filename);

    // Pre-populate with title if provided
    if let Some(title) = title {
        fs::write(&filepath, format!("# {}\n\n", title))?;
    } else {
        fs::write(&filepath, "")?;
    }

    // Open in editor
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
    let status = Command::new(editor)
        .arg(&filepath)
        .status()
        .context("Failed to open editor")?;

    if !status.success() {
        fs::remove_file(&filepath)?;
        anyhow::bail!("Editor exited with error, note not created");
    }

    // Read content and update index with embedding
    let content = fs::read_to_string(&filepath)?;
    let mut index = index::Index::init(&config)?;
    index.add_note_with_embedding(&note_id, &content)?;

    // Git commit
    git::commit(&config.notes_path, &filename, &format!("Add note {}", note_id))?;

    // Sync if requested
    if sync && config.auto_sync {
        if let Err(e) = git::sync(&config.notes_path) {
            eprintln!("Warning: Sync failed ({}). Note committed locally.", e);
        }
    }

    println!("Created note: {}", note_id);
    Ok(())
}
