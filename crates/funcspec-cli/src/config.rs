use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CONFIG_DIR: &str = "funcspec";
const CONFIG_FILE: &str = "config.toml";

/// Environment variable that overrides the stored API key for every command.
pub const API_KEY_ENV: &str = "FUNCSPEC_API_KEY";
/// Environment variable that overrides the stored host for every command.
pub const HOST_ENV: &str = "FUNCSPEC_HOST";

/// Return `FUNCSPEC_API_KEY` if it is set to a non-empty value.
pub fn env_api_key() -> Option<String> {
    std::env::var(API_KEY_ENV).ok().filter(|k| !k.is_empty())
}

/// Where the effective API key comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum KeySource {
    /// `FUNCSPEC_API_KEY` is set and overrides any stored profile.
    Env,
    /// The named profile stored in the global config file.
    Profile(String),
}

/// Per-directory local config stored in `.funcspec` at the repo root.
///
/// Overrides the global profile's `default_project` for commands run within
/// that directory tree. Committed to version control so all contributors share
/// the same project binding.
///
/// Format (TOML):
/// ```toml
/// project = "my-project"
/// ```
#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
pub struct LocalConfig {
    /// Project slug override for this directory tree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl LocalConfig {
    pub const FILE_NAME: &'static str = ".funcspec";

    /// Walk up from `start` looking for a `.funcspec` file, returning the path
    /// of the first one found (if any).
    pub fn find(start: &Path) -> Option<PathBuf> {
        let mut dir = start;
        loop {
            let candidate = dir.join(Self::FILE_NAME);
            if candidate.exists() {
                return Some(candidate);
            }
            dir = dir.parent()?;
        }
    }

    /// Load from the first `.funcspec` found walking up from `start`.
    /// Returns `None` if no file is found or on parse error.
    pub fn find_and_load(start: &Path) -> Option<Self> {
        let path = Self::find(start)?;
        Self::load_from_path(&path).ok()
    }

    /// Load from an explicit path.
    pub fn load_from_path(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        toml::from_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
    }

    /// Save to an explicit path (atomic write).
    pub fn save_to_path(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &content)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Config {
    /// Active profile name
    #[serde(default = "default_profile")]
    pub active_profile: String,

    /// Named profiles keyed by profile name
    #[serde(default)]
    pub profiles: BTreeMap<String, Profile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            active_profile: default_profile(),
            profiles: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub host: String,
    pub api_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_project: Option<String>,
}

fn default_profile() -> String {
    "default".into()
}

impl Config {
    /// Load config from the default path, or return default if not found.
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        Self::load_from_path(&path)
    }

    /// Load config from an explicit path (useful for testing).
    pub fn load_from_path(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config at {}", path.display()))?;
        let config: Config =
            toml::from_str(&content).with_context(|| "Failed to parse config.toml")?;
        Ok(config)
    }

    /// Save config to the default path.
    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        self.save_to_path(&path)
    }

    /// Save config to an explicit path (useful for testing).
    pub fn save_to_path(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config dir {}", parent.display()))?;
        }
        let content = toml::to_string_pretty(self)?;
        // Write atomically via a temp file in the same directory
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, &content)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Get the active profile with environment variable overrides applied.
    ///
    /// `FUNCSPEC_API_KEY` and `FUNCSPEC_HOST` override stored values.
    pub fn active_profile(&self) -> Option<Profile> {
        let env_key = std::env::var("FUNCSPEC_API_KEY").ok();
        let env_host = std::env::var("FUNCSPEC_HOST").ok();

        if env_key.is_some() || env_host.is_some() {
            let stored = self.profiles.get(&self.active_profile);
            return Some(Profile {
                host: env_host
                    .or_else(|| stored.map(|p| p.host.clone()))
                    .unwrap_or_else(|| "https://funcspec.net".into()),
                api_key: env_key
                    .or_else(|| stored.map(|p| p.api_key.clone()))
                    .unwrap_or_default(),
                default_project: stored.and_then(|p| p.default_project.clone()),
            });
        }

        self.profiles.get(&self.active_profile).cloned()
    }

    /// Report where the effective API key comes from, if anywhere.
    pub fn api_key_source(&self) -> Option<KeySource> {
        if env_api_key().is_some() {
            return Some(KeySource::Env);
        }
        self.profiles
            .get(&self.active_profile)
            .filter(|p| !p.api_key.is_empty())
            .map(|_| KeySource::Profile(self.active_profile.clone()))
    }

    /// Return the config file path, respecting `XDG_CONFIG_HOME`.
    pub fn config_path() -> Result<PathBuf> {
        let base = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            PathBuf::from(xdg)
        } else {
            dirs::config_dir().context("Cannot determine config directory")?
        };
        Ok(base.join(CONFIG_DIR).join(CONFIG_FILE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::{Mutex, MutexGuard};

    static ENV_MUTEX: Mutex<()> = Mutex::new(());

    struct EnvGuard<'a> {
        _lock: MutexGuard<'a, ()>,
        saved: Vec<(String, Option<String>)>,
    }

    impl<'a> EnvGuard<'a> {
        fn unset(keys: &[&str]) -> Self {
            let lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
            let saved = keys
                .iter()
                .map(|k| {
                    let v = std::env::var(k).ok();
                    // SAFETY: we hold ENV_MUTEX exclusively across all env-sensitive tests
                    unsafe { std::env::remove_var(k) };
                    (k.to_string(), v)
                })
                .collect();
            Self { _lock: lock, saved }
        }
    }

    impl Drop for EnvGuard<'_> {
        fn drop(&mut self) {
            for (k, v) in &self.saved {
                match v {
                    Some(val) => unsafe { std::env::set_var(k, val) },
                    None => unsafe { std::env::remove_var(k) },
                }
            }
        }
    }

    const ENV_VARS: &[&str] = &["FUNCSPEC_API_KEY", "FUNCSPEC_HOST"];

    fn make_profile(host: &str, key: &str) -> Profile {
        Profile {
            host: host.into(),
            api_key: key.into(),
            default_project: None,
        }
    }

    fn make_config_with_profile() -> Config {
        let mut profiles = BTreeMap::new();
        profiles.insert(
            "default".into(),
            make_profile("https://funcspec.net", "key123"),
        );
        Config {
            active_profile: "default".into(),
            profiles,
        }
    }

    #[test]
    fn default_config_has_no_profiles() {
        let config = Config::default();
        assert!(config.profiles.is_empty());
        assert_eq!(config.active_profile, "default");
    }

    #[test]
    fn active_profile_returns_stored() {
        let _env = EnvGuard::unset(ENV_VARS);
        let config = make_config_with_profile();
        let profile = config.active_profile().unwrap();
        assert_eq!(profile.host, "https://funcspec.net");
        assert_eq!(profile.api_key, "key123");
    }

    #[test]
    fn active_profile_returns_none_when_missing() {
        let _env = EnvGuard::unset(ENV_VARS);
        let config = Config::default();
        assert!(config.active_profile().is_none());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("funcspec").join("config.toml");

        let config = make_config_with_profile();
        config.save_to_path(&path).unwrap();

        let loaded = Config::load_from_path(&path).unwrap();
        assert_eq!(config, loaded);
    }

    #[test]
    fn load_from_missing_path_returns_default() {
        let path = PathBuf::from("/tmp/does_not_exist_12345/config.toml");
        let config = Config::load_from_path(&path).unwrap();
        assert!(config.profiles.is_empty());
    }

    #[test]
    fn toml_roundtrip_preserves_optional_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let mut profiles = BTreeMap::new();
        profiles.insert(
            "work".into(),
            Profile {
                host: "https://my.funcspec.net".into(),
                api_key: "secret".into(),
                default_project: Some("my-proj".into()),
            },
        );
        let config = Config {
            active_profile: "work".into(),
            profiles,
        };
        config.save_to_path(&path).unwrap();

        let loaded = Config::load_from_path(&path).unwrap();
        assert_eq!(
            loaded.profiles["work"].default_project.as_deref(),
            Some("my-proj")
        );
    }

    #[test]
    fn multiple_profiles_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let mut config = Config::default();
        config.profiles.insert(
            "default".into(),
            make_profile("https://funcspec.net", "key1"),
        );
        config.profiles.insert(
            "work".into(),
            make_profile("https://work.funcspec.net", "key2"),
        );
        config.active_profile = "work".into();

        config.save_to_path(&path).unwrap();
        let loaded = Config::load_from_path(&path).unwrap();

        assert_eq!(loaded.active_profile, "work");
        assert_eq!(loaded.profiles.len(), 2);
        assert_eq!(loaded.profiles["default"].api_key, "key1");
        assert_eq!(loaded.profiles["work"].api_key, "key2");
    }

    #[test]
    fn api_key_source_prefers_env() {
        let _env = EnvGuard::unset(ENV_VARS);
        let config = make_config_with_profile();
        assert_eq!(
            config.api_key_source(),
            Some(KeySource::Profile("default".into()))
        );
        unsafe { std::env::set_var("FUNCSPEC_API_KEY", "env_key") };
        assert_eq!(config.api_key_source(), Some(KeySource::Env));
    }

    #[test]
    fn api_key_source_none_without_profile_or_env() {
        let _env = EnvGuard::unset(ENV_VARS);
        assert_eq!(Config::default().api_key_source(), None);
        // An empty env var does not count as a key
        unsafe { std::env::set_var("FUNCSPEC_API_KEY", "") };
        assert_eq!(Config::default().api_key_source(), None);
    }

    #[test]
    fn env_api_key_overrides_stored() {
        let _env = EnvGuard::unset(ENV_VARS);
        // SAFETY: we hold ENV_MUTEX exclusively
        unsafe { std::env::set_var("FUNCSPEC_API_KEY", "env_key") };
        let config = make_config_with_profile();
        let profile = config.active_profile().unwrap();
        assert_eq!(profile.api_key, "env_key");
        assert_eq!(profile.host, "https://funcspec.net");
    }
}
