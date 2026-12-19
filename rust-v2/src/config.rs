use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

const CONFIG_FILE: &str = "config.toml";
const CONFIG_DIRECTORY: &str = "XboxControllerHotkeyRust";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub preferred_controller_guid: Option<String>,
    pub shortcut_controls: Vec<String>,
    pub start_with_windows: bool,
    pub update_checks_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            preferred_controller_guid: None,
            shortcut_controls: vec!["back".into(), "start".into()],
            start_with_windows: false,
            update_checks_enabled: true,
        }
    }
}

impl AppConfig {
    pub fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            (2..=8).contains(&self.shortcut_controls.len()),
            "shortcut must contain between 2 and 8 controls"
        );

        let mut unique = self.shortcut_controls.clone();
        unique.sort_unstable();
        unique.dedup();
        anyhow::ensure!(
            unique.len() == self.shortcut_controls.len(),
            "shortcut controls must be unique"
        );

        anyhow::ensure!(
            self.shortcut_controls
                .iter()
                .all(|control| !control.trim().is_empty()),
            "shortcut controls cannot be empty"
        );

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    path: PathBuf,
    config: AppConfig,
}

impl ConfigStore {
    pub fn load_default() -> Result<Self> {
        let base =
            directories::BaseDirs::new().context("Windows user data directory is unavailable")?;
        let directory = base.data_local_dir().join(CONFIG_DIRECTORY);
        Self::load_from_path(directory.join(CONFIG_FILE))
    }

    pub fn load_from_path(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();

        if !path.exists() {
            let store = Self {
                path,
                config: AppConfig::default(),
            };
            store.save()?;
            info!("created default Rust configuration");
            return Ok(store);
        }

        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        let config: AppConfig =
            toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))?;
        config
            .validate()
            .context("configuration validation failed")?;

        Ok(Self { path, config })
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed creating {}", parent.display()))?;
        }

        let serialized = toml::to_string_pretty(&self.config)
            .context("failed serializing application configuration")?;
        let temporary = self.path.with_extension("toml.tmp");

        fs::write(&temporary, serialized)
            .with_context(|| format!("failed writing {}", temporary.display()))?;
        fs::rename(&temporary, &self.path)
            .with_context(|| format!("failed replacing {}", self.path.display()))?;

        Ok(())
    }

    pub fn replace(&mut self, config: AppConfig) -> Result<()> {
        config.validate()?;
        self.config = config;
        if let Err(error) = self.save() {
            warn!(%error, "configuration save failed");
            return Err(error);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_shortcut_is_back_and_start() {
        let config = AppConfig::default();
        assert_eq!(config.shortcut_controls, ["back", "start"]);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_shortcut_controls() {
        let mut config = AppConfig::default();
        config.shortcut_controls = vec!["back".into(), "back".into()];
        assert!(config.validate().is_err());
    }

    #[test]
    fn config_round_trips_through_disk() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        let store = ConfigStore::load_from_path(&path).unwrap();
        assert_eq!(store.config(), &AppConfig::default());

        let loaded = ConfigStore::load_from_path(&path).unwrap();
        assert_eq!(loaded.config(), &AppConfig::default());
    }
}
