use anyhow::Result;
use crate::{config, index, scanner, matcher};

pub fn execute(query: &str) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Lazy index rebuild
    if index.count_notes()? == 0 {
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    // Use fuzzy matching to find the note
    let note_id = matcher::find_note(&index, query)?;

    // Get and display the note content
    let content = index.get_note(&note_id)?
        .ok_or_else(|| anyhow::anyhow!("Note {} not found in index", note_id))?;

    println!("{}", content);

    Ok(())
}
