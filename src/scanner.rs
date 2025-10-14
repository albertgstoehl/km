use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use crate::config::Config;
use crate::index::Index;
use crate::types::{NoteId, NoteIdExt};

pub struct Scanner<'a> {
    config: &'a Config,
}

impl<'a> Scanner<'a> {
    pub fn new(config: &'a Config) -> Self {
        Scanner { config }
    }

    pub fn scan_notes(&self) -> Result<Vec<(NoteId, PathBuf)>> {
        let mut notes = Vec::new();

        let entries = fs::read_dir(&self.config.notes_path)
            .context("Failed to read notes directory")?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() {
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if let Some(id) = NoteId::from_filename(filename) {
                        notes.push((id, path));
                    }
                }
            }
        }

        notes.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(notes)
    }

    pub fn rebuild_index(&self, index: &mut Index) -> Result<()> {
        index.clear()?;

        let note_files = self.scan_notes()?;
        println!("Found {} notes", note_files.len());

        // First pass: Add notes to index
        let mut notes_data = Vec::new();
        for (id, path) in note_files {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("Failed to read note {}", id))?;

            index.add_note(&id, &content)?;
            notes_data.push((id.to_string(), content));
        }

        // Second pass: Generate and store embeddings
        if !notes_data.is_empty() {
            println!("Generating embeddings...");

            let texts: Vec<&str> = notes_data.iter().map(|(_, content)| content.as_str()).collect();
            let embeddings = crate::embeddings::generate_embeddings_batch(texts)?;

            for ((id, _), embedding) in notes_data.iter().zip(embeddings.iter()) {
                index.store_embedding(id, embedding)?;
            }

            println!("✓ Indexed {} notes with embeddings", notes_data.len());
        }

        Ok(())
    }
}
