use anyhow::Result;
use crate::{config, git};

pub fn execute() -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    println!("Syncing notes...");
    git::sync(&config.notes_path)?;
    println!("Sync complete.");

    Ok(())
}
