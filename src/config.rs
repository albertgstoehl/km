use anyhow::{Context, Result};
use std::path::PathBuf;
use std::fs;

#[derive(Debug, Clone)]
pub struct Config {
    pub notes_path: PathBuf,
    pub km_dir: PathBuf,
    pub index_db_path: PathBuf,
    pub auto_sync: bool,
    pub git_remote: String,
}

impl Config {
    pub fn new(notes_path: &str) -> Result<Self> {
        let notes_path = PathBuf::from(notes_path);
        let km_dir = notes_path.join(".km");
        let index_db_path = km_dir.join("index.db");

        Ok(Config {
            notes_path,
            km_dir,
            index_db_path,
            auto_sync: true,
            git_remote: "origin".to_string(),
        })
    }

    pub fn ensure_directories(&self) -> Result<()> {
        fs::create_dir_all(&self.km_dir)
            .context("Failed to create .km directory")?;
        Ok(())
    }

    pub fn from_env() -> Result<Self> {
        let notes_path = std::env::var("KM_NOTES_PATH")
            .context("KM_NOTES_PATH environment variable not set")?;
        Self::new(&notes_path)
    }
}
