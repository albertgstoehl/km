use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute() -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;
    let scanner = scanner::Scanner::new(&config);

    println!("Rebuilding index...");
    scanner.rebuild_index(&mut index)?;

    let count = index.count_notes()?;
    println!("Index rebuilt. {} notes indexed.", count);

    Ok(())
}
