use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute(recent: usize) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Lazy index rebuild
    if index.count_notes()? == 0 {
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    let notes = index.list_recent(recent)?;

    for (id, content) in notes {
        let first_line = content.lines().next().unwrap_or("");
        println!("{} | {}", id, first_line);
    }

    Ok(())
}
