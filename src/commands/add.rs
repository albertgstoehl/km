use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use crate::{config, types, index, git};

pub fn execute(file_path: &str, sync: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;
    config.ensure_git_initialized()?;

    let source_path = Path::new(file_path);
    if !source_path.exists() {
        anyhow::bail!("File not found: {}", file_path);
    }

    // Read content from source file
    let content = fs::read_to_string(source_path)
        .context("Failed to read source file")?;

    // Generate new timestamp ID and destination path
    let note_id = types::generate_timestamp_id();
    let filename = format!("{}.md", note_id);
    let dest_path = config.notes_path.join(&filename);

    // Copy content to new note
    fs::write(&dest_path, &content)
        .context("Failed to write note file")?;

    // Add to index with embedding
    let mut index = index::Index::init(&config)?;
    index.add_note_with_embedding(&note_id, &content)?;

    // Git commit
    git::commit(&config.notes_path, &filename, &format!("Add note {} from {}", note_id, file_path))?;

    // Sync if requested
    if sync && config.auto_sync {
        if let Err(e) = git::sync(&config.notes_path) {
            eprintln!("Warning: Sync failed ({}). Note committed locally.", e);
        }
    }

    println!("Imported as: {}", note_id);
    Ok(())
}
