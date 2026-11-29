//! Configuration and BYO-key loading for the OpenAI-compatible client.
//!
//! Values are read from `config.toml` and can be overridden with the three
//! workspace-standard `HARNESS_*` environment variables. API keys never
//! appear in the `Debug` representation.

use serde::Deserialize;
use std::env;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_MODEL: &str = "gpt-4o-mini";

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_owned(),
            api_key: None,
            model: DEFAULT_MODEL.to_owned(),
        }
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key.as_ref().map(|_| "[REDACTED]"))
            .field("model", &self.model)
            .finish()
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "cannot read {}: {source}", path.display())
            }
            Self::Parse { path, source } => {
                write!(formatter, "invalid TOML in {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Default, Deserialize)]
struct FileConfig {
    base_url: Option<String>,
    api_key: Option<String>,
    model: Option<String>,
}

impl Config {
    /// Load `config.toml` from the current directory, then apply environment overrides.
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(
            env::current_dir().expect("current directory must be available"),
            env::vars(),
        )
    }

    /// Load configuration from `cwd`; the iterable makes precedence testable without
    /// modifying the process environment.
    pub fn load_from<I, K, V>(cwd: impl AsRef<Path>, variables: I) -> Result<Self, ConfigError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let path = cwd.as_ref().join("config.toml");
        let mut config = if path.exists() {
            let text = fs::read_to_string(&path).map_err(|source| ConfigError::Io {
                path: path.clone(),
                source,
            })?;
            let file: FileConfig = toml::from_str(&text).map_err(|source| ConfigError::Parse {
                path: path.clone(),
                source,
            })?;
            Self {
                base_url: file.base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_owned()),
                api_key: file.api_key,
                model: file.model.unwrap_or_else(|| DEFAULT_MODEL.to_owned()),
            }
        } else {
            Self::default()
        };

        for (key, value) in variables {
            match key.as_ref() {
                "HARNESS_BASE_URL" => config.base_url = value.as_ref().to_owned(),
                "HARNESS_API_KEY" => config.api_key = Some(value.as_ref().to_owned()),
                "HARNESS_MODEL" => config.model = value.as_ref().to_owned(),
                _ => {}
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!("termblock-config-{suffix}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn file_values_load_and_environment_wins() {
        let directory = temp_dir();
        fs::write(
            directory.join("config.toml"),
            "base_url = 'http://file/v1'\napi_key = 'file-secret'\nmodel = 'file-model'\n",
        )
        .unwrap();
        let config = Config::load_from(
            &directory,
            [
                ("HARNESS_API_KEY", "env-secret"),
                ("HARNESS_MODEL", "env-model"),
            ],
        )
        .unwrap();
        assert_eq!(config.base_url, "http://file/v1");
        assert_eq!(config.api_key.as_deref(), Some("env-secret"));
        assert_eq!(config.model, "env-model");
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn debug_never_contains_secret() {
        let config = Config {
            api_key: Some("super-secret-key".into()),
            ..Config::default()
        };
        let debug = format!("{config:?}");
        assert!(!debug.contains("super-secret-key"));
        assert!(debug.contains("REDACTED"));
    }
}
