use anyhow::{Context, Result};
use std::fs;
use std::process::Command;
use crate::{config, types, index, git};

pub fn execute(citation: &str, title: Option<&str>, related_note: Option<&str>, sync: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;
    config.ensure_git_initialized()?;

    let note_id = types::generate_timestamp_id();
    let filename = format!("{}.md", note_id);
    let filepath = config.notes_path.join(&filename);

    // Prepare initial content with citation and optional title
    let mut content = String::new();
    content.push_str(&format!("# Literature: {}\n\n", citation));

    if let Some(title_text) = title {
        content.push_str(&format!("**Title:** {}\n\n", title_text));
    }

    content.push_str("## Notes\n\n");

    // Add link to related note if provided
    if let Some(related_id) = related_note {
        content.push_str(&format!("Related: [[{}]]\n\n", related_id));
    }

    // Write initial content
    fs::write(&filepath, &content)?;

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

    // Read final content and update index with embedding
    let final_content = fs::read_to_string(&filepath)?;
    let mut index = index::Index::init(&config)?;
    index.add_note_with_embedding(&note_id, &final_content)?;

    // Git commit
    git::commit(&config.notes_path, &filename, &format!("Add literature note {}", note_id))?;

    // Sync if requested
    if sync && config.auto_sync {
        if let Err(e) = git::sync(&config.notes_path) {
            eprintln!("Warning: Sync failed ({}). Note committed locally.", e);
        }
    }

    println!("Created literature note: {}", note_id);
    Ok(())
}
