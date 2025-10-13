use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute(query: &str) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Check if index needs rebuilding (lazy indexing)
    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    let results = index.search(query)?;

    if results.is_empty() {
        println!("No notes found matching '{}'", query);
        return Ok(());
    }

    for result in results {
        let first_line = result.content.lines().next().unwrap_or("");
        println!("{} | {} | {}", result.id, first_line, result.snippet);
    }

    Ok(())
}
