use crate::config::schema::Config;
use crate::utils::helpers::data_dir;
use config::{Config as ConfigBuilder, Environment, File, FileFormat};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct ConfigLoader {
    cli_path: Option<PathBuf>,
}

impl ConfigLoader {
    pub fn new() -> Self {
        Self { cli_path: None }
    }

    pub fn with_cli_path(mut self, path: Option<PathBuf>) -> Self {
        self.cli_path = path;
        self
    }

    pub fn default_paths() -> Vec<PathBuf> {
        let mut paths = vec![];
        let cwd = std::env::current_dir().ok();
        if let Some(cwd) = cwd {
            paths.push(cwd.join(".rustclaw").join("config.json"));
        }
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        paths.push(home.join(".rustclaw").join("config.json"));
        paths
    }

    pub fn load(&self) -> Config {
        let mut builder = ConfigBuilder::builder();

        let default_paths = Self::default_paths();

        // Lowest priority: ~/.rustclaw/config.json
        if let Some(path) = default_paths.get(1) {
            if path.exists() {
                builder = builder.add_source(File::from(path.as_path()));
            }
        }

        // Next: ./.rustclaw/config.json
        if let Some(path) = default_paths.get(0) {
            if path.exists() {
                builder = builder.add_source(File::from(path.as_path()));
            }
        }

        // Env overrides
        builder = builder.add_source(
            Environment::with_prefix("RUSTCLAW")
                .separator("__")
                .try_parsing(true),
        );

        // If env provides config json directly, merge it
        if let Ok(json_str) = std::env::var("RUSTCLAW_CONFIG_JSON") {
            if let Ok(val) = serde_json::from_str::<Value>(&json_str) {
                builder = builder.add_source(File::from_str(&val.to_string(), FileFormat::Json));
            }
        }

        // CLI override path
        if let Some(path) = &self.cli_path {
            if path.exists() {
                builder = builder.add_source(File::from(path.as_path()));
            }
        } else if let Ok(path) = std::env::var("RUSTCLAW_CONFIG") {
            let p = PathBuf::from(path);
            if p.exists() {
                builder = builder.add_source(File::from(p));
            }
        }

        let config = builder.build();
        match config {
            Ok(cfg) => cfg.try_deserialize().unwrap_or_default(),
            Err(_) => Config::default(),
        }
    }

    pub fn save(config: &Config, path: Option<&Path>) -> std::io::Result<PathBuf> {
        let target = match path {
            Some(p) => p.to_path_buf(),
            None => data_dir().join("config.json"),
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(config).unwrap_or_else(|_| "{}".to_string());
        std::fs::write(&target, content)?;
        Ok(target)
    }

    pub fn data_dir() -> PathBuf {
        data_dir()
    }
}
