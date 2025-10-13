use anyhow::{Context, Result};
use std::path::PathBuf;
use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigFile {
    pub notes_path: String,
    pub auto_sync: bool,
    pub git_remote: String,
}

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

    pub fn from_config_file() -> Result<Self> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?
            .join("km");

        let config_path = config_dir.join("config.toml");

        if !config_path.exists() {
            anyhow::bail!("km not initialized. Run 'km init' first.");
        }

        let contents = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;

        let config_file: ConfigFile = toml::from_str(&contents)
            .context("Failed to parse config file")?;

        Self::new(&config_file.notes_path)
    }

    pub fn save_config_file(&self) -> Result<()> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?
            .join("km");

        fs::create_dir_all(&config_dir)
            .context("Failed to create config directory")?;

        let config_file = ConfigFile {
            notes_path: self.notes_path.to_str().unwrap().to_string(),
            auto_sync: self.auto_sync,
            git_remote: self.git_remote.clone(),
        };

        let toml_string = toml::to_string_pretty(&config_file)
            .context("Failed to serialize config")?;

        let config_path = config_dir.join("config.toml");
        fs::write(&config_path, toml_string)
            .context("Failed to write config file")?;

        Ok(())
    }

    pub fn ensure_git_initialized(&self) -> Result<()> {
        let git_dir = self.notes_path.join(".git");
        if !git_dir.exists() {
            anyhow::bail!(
                "Git repository not found at {}. Run 'km init' to set up.",
                self.notes_path.display()
            );
        }
        Ok(())
    }
}
