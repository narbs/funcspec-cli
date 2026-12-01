//! Shared "is there a newer funcspec?" logic, used by `doctor`, `upgrade`
//! and the passive one-line notice printed after ordinary commands.
//!
//! The latest release tag is fetched from the GitHub releases API and cached
//! for 24h in `version_cache.json` next to the config file. The cache is keyed
//! by the running CLI version, so a freshly upgraded binary re-checks.

use std::cmp::Ordering;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::Config;

pub const REPO: &str = "narbs/funcspec-cli";
const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/narbs/funcspec-cli/releases/latest";
const VERSION_CACHE_FILE: &str = "version_cache.json";
const CACHE_TTL_HOURS: i64 = 24;
/// Set to any non-empty value to turn off the passive update notice.
pub const NO_UPDATE_CHECK_ENV: &str = "FUNCSPEC_NO_UPDATE_CHECK";

/// The version of the running binary.
pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// ── Semver comparison ─────────────────────────────────────────────────────────

/// A parsed `MAJOR.MINOR.PATCH[-pre]` version. Build metadata (`+…`) is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    core: (u64, u64, u64),
    pre: Option<String>,
}

impl Version {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('v');
        let s = s.split('+').next()?;
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_string())),
            Some(_) => return None,
            None => (s, None),
        };
        let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
        let v = (it.next()??, it.next()??, it.next()??);
        if it.next().is_some() {
            return None;
        }
        Some(Self { core: v, pre })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                // A pre-release sorts before the release it precedes.
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// True when `candidate` is a strictly newer version than `current`.
/// Unparseable input is never considered newer.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (Version::parse(candidate), Version::parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

// ── Fetching ──────────────────────────────────────────────────────────────────

/// Fetch the latest (non-prerelease) release version from GitHub, without
/// the leading `v`. Always hits the network and refreshes the cache.
pub async fn fetch_latest(timeout: Duration) -> Result<String> {
    let resp = reqwest::Client::new()
        .get(LATEST_RELEASE_URL)
        .header("User-Agent", format!("funcspec-cli/{}", current_version()))
        .header("Accept", "application/vnd.github+json")
        .timeout(timeout)
        .send()
        .await
        .context("could not reach GitHub to check for the latest release")?;
    if !resp.status().is_success() {
        anyhow::bail!(
            "GitHub returned HTTP {} for the latest release",
            resp.status()
        );
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .context("could not parse the GitHub release response")?;
    let tag = json
        .get("tag_name")
        .and_then(|t| t.as_str())
        .context("GitHub release response has no tag_name")?
        .trim_start_matches('v')
        .to_string();
    if Version::parse(&tag).is_none() {
        anyhow::bail!("latest release tag {tag:?} is not a version");
    }
    let mut cache = load_cache().unwrap_or_default();
    cache.latest = tag.clone();
    cache.checked_at = Utc::now();
    cache.cli_version = current_version().to_string();
    save_cache(&cache);
    Ok(tag)
}

/// Latest version from the cache if it is fresh, otherwise from GitHub.
pub async fn latest_version(timeout: Duration) -> Result<String> {
    if let Some(latest) = fresh_cached_latest() {
        return Ok(latest);
    }
    fetch_latest(timeout).await
}

// ── Cache ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionCache {
    pub latest: String,
    pub checked_at: DateTime<Utc>,
    pub cli_version: String,
    /// When the passive "new version available" line was last shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified_at: Option<DateTime<Utc>>,
}

impl Default for VersionCache {
    fn default() -> Self {
        Self {
            latest: String::new(),
            checked_at: DateTime::<Utc>::UNIX_EPOCH,
            cli_version: String::new(),
            notified_at: None,
        }
    }
}

impl VersionCache {
    /// Fresh = written by this CLI version within the TTL.
    fn is_fresh(&self, now: DateTime<Utc>) -> bool {
        self.cli_version == current_version()
            && !self.latest.is_empty()
            && (now - self.checked_at).num_hours() < CACHE_TTL_HOURS
    }
}

fn cache_path() -> Option<PathBuf> {
    Config::config_path()
        .ok()?
        .parent()
        .map(|p| p.join(VERSION_CACHE_FILE))
}

fn load_cache() -> Option<VersionCache> {
    let data = std::fs::read_to_string(cache_path()?).ok()?;
    serde_json::from_str(&data).ok()
}

fn save_cache(cache: &VersionCache) {
    let Some(path) = cache_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(data) = serde_json::to_string(cache) {
        let _ = std::fs::write(&path, data);
    }
}

/// The cached latest version, if the cache is fresh.
pub fn fresh_cached_latest() -> Option<String> {
    load_cache()
        .filter(|c| c.is_fresh(Utc::now()))
        .map(|c| c.latest)
}

// ── Passive notice ────────────────────────────────────────────────────────────

/// Whether the passive notice may run at all for this invocation: an
/// interactive terminal on both stdout and stderr, not CI, not opted out.
pub fn notice_enabled() -> bool {
    let env_set = |k: &str| std::env::var(k).is_ok_and(|v| !v.is_empty());
    !env_set(NO_UPDATE_CHECK_ENV)
        && !env_set("CI")
        && std::io::stdout().is_terminal()
        && std::io::stderr().is_terminal()
}

/// Make sure the cache is fresh, fetching with a short timeout if needed.
/// Errors are swallowed: the notice must never break a command.
pub async fn refresh_cache_quietly() {
    if fresh_cached_latest().is_none() {
        let _ = fetch_latest(Duration::from_secs(2)).await;
    }
}

/// The line to show if a newer version is cached and the user has not been
/// told in the last 24h. Records that the notice was shown.
pub fn take_notice() -> Option<String> {
    let mut cache = load_cache()?;
    let now = Utc::now();
    if !cache.is_fresh(now) || !is_newer(&cache.latest, current_version()) {
        return None;
    }
    if cache
        .notified_at
        .is_some_and(|t| (now - t).num_hours() < CACHE_TTL_HOURS)
    {
        return None;
    }
    cache.notified_at = Some(now);
    save_cache(&cache);
    Some(
        rust_i18n::t!(
            "cmd.upgrade.msg.notice",
            latest = cache.latest,
            current = current_version()
        )
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions() {
        assert_eq!(Version::parse("v1.2.3").unwrap().core, (1, 2, 3));
        assert_eq!(Version::parse("0.2.55").unwrap().core, (0, 2, 55));
        assert_eq!(
            Version::parse("1.0.0-rc1").unwrap().pre.as_deref(),
            Some("rc1")
        );
        assert_eq!(Version::parse("1.0.0+abc").unwrap().core, (1, 0, 0));
        assert!(Version::parse("1.2").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::parse("x.y.z").is_none());
        assert!(Version::parse("1.2.3-").is_none());
        assert!(Version::parse("").is_none());
    }

    #[test]
    fn compares_numerically_not_lexically() {
        assert!(is_newer("0.2.10", "0.2.9"));
        assert!(!is_newer("0.2.9", "0.2.10"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.2.55", "0.2.55"));
    }

    #[test]
    fn dev_build_newer_than_release_is_not_outdated() {
        assert!(!is_newer("0.2.55", "0.2.56"));
    }

    #[test]
    fn prerelease_sorts_before_release() {
        assert!(is_newer("1.0.0", "1.0.0-rc1"));
        assert!(!is_newer("1.0.0-rc1", "1.0.0"));
        assert!(is_newer("1.0.0-rc2", "1.0.0-rc1"));
    }

    #[test]
    fn garbage_is_never_newer() {
        assert!(!is_newer("", "0.1.0"));
        assert!(!is_newer("latest", "0.1.0"));
        assert!(!is_newer("1.0.0", "garbage"));
    }

    #[test]
    fn cache_roundtrip_and_old_format_compat() {
        let cache = VersionCache {
            latest: "0.3.0".into(),
            checked_at: Utc::now(),
            cli_version: current_version().into(),
            notified_at: None,
        };
        let json = serde_json::to_string(&cache).unwrap();
        assert!(!json.contains("notified_at"));
        let back: VersionCache = serde_json::from_str(&json).unwrap();
        assert_eq!(back.latest, "0.3.0");
        assert!(back.is_fresh(Utc::now()));
    }

    #[test]
    fn cache_freshness() {
        let now = Utc::now();
        let mut c = VersionCache {
            latest: "9.9.9".into(),
            checked_at: now - chrono::Duration::hours(25),
            cli_version: current_version().into(),
            notified_at: None,
        };
        assert!(!c.is_fresh(now), "older than TTL");
        c.checked_at = now;
        assert!(c.is_fresh(now));
        c.cli_version = "0.0.1".into();
        assert!(!c.is_fresh(now), "written by a different CLI version");
    }
}
