//! `funcspec upgrade` (alias `self-update`): update the CLI to the latest
//! release using the method it was installed with.
//!
//! - Homebrew → `brew upgrade narbs/funcspec/funcspec`
//! - Cargo    → `cargo install funcspec-cli --locked --force`
//! - Script   → download the release archive for this build's target, verify
//!   its SHA256 against `checksums.sha256`, and replace the running binary.
//!   This covers install.sh, manual downloads and Windows.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use colored::Colorize;
use rust_i18n::t;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::update_check::{self, REPO, Version, current_version, is_newer};

const BREW_FORMULA: &str = "narbs/funcspec/funcspec";
const CRATE_NAME: &str = "funcspec-cli";
/// The target triple this binary was built for (set by build.rs).
const BUILD_TARGET: &str = env!("FUNCSPEC_TARGET");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Brew,
    Cargo,
    Script,
}

impl Method {
    fn label(self) -> String {
        match self {
            Method::Brew => t!("cmd.upgrade.msg.method_brew"),
            Method::Cargo => t!("cmd.upgrade.msg.method_cargo"),
            Method::Script => t!("cmd.upgrade.msg.method_script"),
        }
        .to_string()
    }
}

pub struct UpgradeArgs {
    pub check: bool,
    pub yes: bool,
    pub force: bool,
    pub json: bool,
    pub method: Option<Method>,
    pub to: Option<String>,
    pub timeout: u64,
}

pub fn build_command() -> clap::Command {
    use clap::{Arg, ArgAction, ArgGroup};
    clap::Command::new("upgrade")
        .visible_alias("self-update")
        .about(t!("cmd.upgrade.about").to_string())
        .long_about(t!("cmd.upgrade.long_about").to_string())
        .arg(
            Arg::new("check")
                .long("check")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.check").to_string()),
        )
        .arg(
            Arg::new("yes")
                .long("yes")
                .short('y')
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.yes").to_string()),
        )
        .arg(
            Arg::new("force")
                .long("force")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.force").to_string()),
        )
        .arg(
            Arg::new("to")
                .long("to")
                .value_name("VERSION")
                .help(t!("cmd.upgrade.to").to_string()),
        )
        .arg(
            Arg::new("brew")
                .long("brew")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.brew").to_string()),
        )
        .arg(
            Arg::new("cargo")
                .long("cargo")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.cargo").to_string()),
        )
        .arg(
            Arg::new("script")
                .long("script")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.script").to_string()),
        )
        .group(ArgGroup::new("method").args(["brew", "cargo", "script"]))
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help(t!("cmd.upgrade.json").to_string()),
        )
}

pub fn from_arg_matches(m: &clap::ArgMatches) -> UpgradeArgs {
    let method = if m.get_flag("brew") {
        Some(Method::Brew)
    } else if m.get_flag("cargo") {
        Some(Method::Cargo)
    } else if m.get_flag("script") {
        Some(Method::Script)
    } else {
        None
    };
    UpgradeArgs {
        check: m.get_flag("check"),
        yes: m.get_flag("yes"),
        force: m.get_flag("force"),
        json: m.get_flag("json"),
        method,
        to: m
            .get_one::<String>("to")
            .map(|v| v.trim_start_matches('v').to_string()),
        timeout: crate::context::timeout_override().unwrap_or(30),
    }
}

#[derive(Serialize)]
struct Report<'a> {
    current: &'a str,
    target: &'a str,
    latest: Option<&'a str>,
    update_available: bool,
    method: Method,
    detected_method: Method,
    install_path: String,
    upgraded: bool,
}

pub async fn run(args: UpgradeArgs, format: crate::output::OutputFormat) -> Result<()> {
    let json = args.json || matches!(format.resolve(), crate::output::OutputFormat::Json);
    let current = current_version();

    let exe = std::env::current_exe().context("cannot locate the running funcspec binary")?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let detected = detect_method(&exe, &cargo_bin_dir());
    let method = args.method.unwrap_or(detected);

    if let Some(to) = &args.to {
        if Version::parse(to).is_none() {
            bail!("{}", t!("cmd.upgrade.msg.invalid_to", to = to));
        }
        if method == Method::Brew {
            bail!("{}", t!("cmd.upgrade.msg.brew_no_to"));
        }
    }

    // Always ask GitHub (not the 24h cache): the user asked explicitly.
    let latest = if args.to.is_some() && !args.check {
        update_check::fetch_latest(Duration::from_secs(args.timeout))
            .await
            .ok()
    } else {
        Some(update_check::fetch_latest(Duration::from_secs(args.timeout)).await?)
    };
    let target = args
        .to
        .clone()
        .or_else(|| latest.clone())
        .expect("target is --to or latest");
    let update_available = latest.as_deref().is_some_and(|l| is_newer(l, current));
    let differs = target != current;

    let mut report = Report {
        current,
        target: &target,
        latest: latest.as_deref(),
        update_available,
        method,
        detected_method: detected,
        install_path: exe.display().to_string(),
        upgraded: false,
    };

    if args.check {
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else if update_available {
            println!(
                "{}",
                t!(
                    "cmd.upgrade.msg.available",
                    latest = target.green().bold(),
                    current = current
                )
            );
        } else {
            println!("{}", t!("cmd.upgrade.msg.up_to_date", current = current));
        }
        if update_available {
            std::process::exit(1);
        }
        return Ok(());
    }

    let wanted = (args.to.is_some() && differs) || is_newer(&target, current);
    if !wanted && !args.force {
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "{}",
                t!("cmd.upgrade.msg.already_up_to_date", current = current)
            );
            if is_newer(current, &target) {
                println!("{}", t!("cmd.upgrade.msg.ahead", latest = target));
            }
        }
        return Ok(());
    }

    // ── Plan ──
    let action = match method {
        Method::Brew => format!("brew upgrade {BREW_FORMULA}"),
        Method::Cargo => cargo_args(args.to.as_deref())
            .iter()
            .fold("cargo".to_string(), |acc, a| acc + " " + a),
        Method::Script => t!(
            "cmd.upgrade.msg.plan_download",
            asset = asset_name(&target, BUILD_TARGET),
            path = exe.display()
        )
        .to_string(),
    };
    let confirm_prompt = if is_newer(current, &target) {
        t!("cmd.upgrade.msg.confirm_downgrade")
    } else if differs {
        t!("cmd.upgrade.msg.confirm_upgrade")
    } else {
        t!("cmd.upgrade.msg.confirm_reinstall")
    };
    let say = |s: String| {
        if json {
            eprintln!("{s}");
        } else {
            println!("{s}");
        }
    };
    say(format!("funcspec {} → {}", current, target.green().bold()));
    say(t!(
        "cmd.upgrade.msg.installed_via",
        method = detected.label(),
        path = exe.display()
    )
    .to_string());
    if method != detected {
        eprintln!(
            "{} {}",
            "warning:".yellow().bold(),
            t!(
                "cmd.upgrade.msg.mismatch",
                detected = detected.label(),
                method = method.label()
            )
        );
    }
    say(t!("cmd.upgrade.msg.will_run", action = action).to_string());

    if !args.yes {
        if !std::io::stdin().is_terminal() {
            bail!("{}", t!("cmd.upgrade.msg.need_yes"));
        }
        let ok = dialoguer::Confirm::new()
            .with_prompt(confirm_prompt.to_string())
            .default(true)
            .interact()?;
        if !ok {
            say(t!("cmd.upgrade.msg.cancelled").to_string());
            return Ok(());
        }
    }

    // ── Execute ──
    match method {
        Method::Brew => run_tool("brew", &["upgrade", BREW_FORMULA], json)?,
        Method::Cargo => {
            let a = cargo_args(args.to.as_deref());
            let a: Vec<&str> = a.iter().map(String::as_str).collect();
            cargo_upgrade(&exe, method == detected, &a, json)?
        }
        Method::Script => script_upgrade(&exe, &target, args.timeout, json).await?,
    }

    report.upgraded = true;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "{} {}",
            "✓".green().bold(),
            t!("cmd.upgrade.msg.installed", version = target)
        );
    }
    Ok(())
}

// ── Detection ─────────────────────────────────────────────────────────────────

fn cargo_bin_dir() -> Option<PathBuf> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".cargo")))?;
    let bin = home.join("bin");
    Some(bin.canonicalize().unwrap_or(bin))
}

/// Infer how the binary at `exe` (already canonicalised) was installed.
pub fn detect_method(exe: &Path, cargo_bin: &Option<PathBuf>) -> Method {
    let s = exe.to_string_lossy().replace('\\', "/");
    if ["/Cellar/", "/opt/homebrew/", "/linuxbrew/", "/.linuxbrew/"]
        .iter()
        .any(|m| s.contains(m))
    {
        return Method::Brew;
    }
    if let Some(bin) = cargo_bin
        && exe.parent() == Some(bin.as_path())
    {
        return Method::Cargo;
    }
    Method::Script
}

// ── Brew / cargo ──────────────────────────────────────────────────────────────

fn cargo_args(to: Option<&str>) -> Vec<String> {
    let mut a = vec![
        "install".to_string(),
        CRATE_NAME.to_string(),
        "--locked".to_string(),
        "--force".to_string(),
    ];
    if let Some(v) = to {
        a.push("--version".into());
        a.push(v.into());
    }
    a
}

/// Run an external tool, streaming its output. In JSON mode its stdout goes
/// to our stderr so stdout stays a single JSON document.
fn run_tool(program: &str, args: &[&str], json: bool) -> Result<()> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if json {
        cmd.stdout(Stdio::from(std::io::stderr()));
    }
    let status = cmd.status().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            anyhow::anyhow!(
                "{}",
                t!("cmd.upgrade.msg.tool_not_found", program = program)
            )
        } else {
            anyhow::anyhow!("failed to run {program}: {e}")
        }
    })?;
    if !status.success() {
        bail!(
            "{}",
            t!(
                "cmd.upgrade.msg.tool_failed",
                command = format!("{program} {}", args.join(" ")),
                status = status
            )
        );
    }
    Ok(())
}

/// Run `cargo install`. On Windows a running .exe cannot be overwritten but
/// can be renamed, so when cargo is about to replace this very binary, move it
/// aside first and put it back if cargo fails.
fn cargo_upgrade(exe: &Path, replaces_self: bool, args: &[&str], json: bool) -> Result<()> {
    if !(cfg!(windows) && replaces_self) {
        return run_tool("cargo", args, json);
    }
    let aside = exe.with_extension("exe.old");
    let _ = std::fs::remove_file(&aside);
    std::fs::rename(exe, &aside)
        .with_context(|| format!("moving {} aside before cargo install", exe.display()))?;
    let result = run_tool("cargo", args, json);
    if result.is_err() && !exe.exists() {
        let _ = std::fs::rename(&aside, exe);
    }
    result
}

// ── Script (direct download) ──────────────────────────────────────────────────

fn archive_ext(target: &str) -> &'static str {
    if target.contains("windows") || target.contains("apple") {
        "zip"
    } else {
        "tar.gz"
    }
}

/// Release asset name, matching .github/workflows/release.yml.
pub fn asset_name(version: &str, target: &str) -> String {
    format!("funcspec-v{version}-{target}.{}", archive_ext(target))
}

fn binary_name() -> &'static str {
    if cfg!(windows) {
        "funcspec.exe"
    } else {
        "funcspec"
    }
}

/// Find the SHA256 for `asset` in a `checksums.sha256` file.
pub fn find_checksum<'a>(checksums: &'a str, asset: &str) -> Option<&'a str> {
    checksums.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let sum = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        (name == asset).then_some(sum)
    })
}

async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let resp = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("downloading {url}"))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        bail!("not found: {url}");
    }
    if !resp.status().is_success() {
        bail!("HTTP {} downloading {url}", resp.status());
    }
    Ok(resp.bytes().await?.to_vec())
}

async fn script_upgrade(exe: &Path, version: &str, timeout: u64, json: bool) -> Result<()> {
    let dir = exe
        .parent()
        .context("the running binary has no parent directory")?;
    ensure_writable(dir, exe)?;

    let asset = asset_name(version, BUILD_TARGET);
    let base = format!("https://github.com/{REPO}/releases/download/v{version}");
    let client = reqwest::Client::builder()
        .user_agent(format!("funcspec-cli/{}", current_version()))
        .timeout(Duration::from_secs(timeout.max(120)))
        .build()?;

    let spinner = (!json && std::io::stderr().is_terminal()).then(|| {
        let pb = indicatif::ProgressBar::new_spinner();
        pb.enable_steady_tick(Duration::from_millis(100));
        pb.set_message(t!("cmd.upgrade.msg.downloading", asset = asset).to_string());
        pb
    });
    let result = async {
        let checksums =
            String::from_utf8(download(&client, &format!("{base}/checksums.sha256")).await?)
                .context("checksums.sha256 is not text")?;
        let archive = download(&client, &format!("{base}/{asset}"))
            .await
            .with_context(|| {
                t!(
                    "cmd.upgrade.msg.no_platform_asset",
                    target = BUILD_TARGET,
                    version = version
                )
                .to_string()
            })?;
        Ok::<_, anyhow::Error>((checksums, archive))
    }
    .await;
    if let Some(pb) = &spinner {
        pb.finish_and_clear();
    }
    let (checksums, archive) = result?;

    let expected = find_checksum(&checksums, &asset)
        .with_context(|| t!("cmd.upgrade.msg.checksum_missing", asset = asset).to_string())?;
    let digest = Sha256::digest(&archive);
    let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    if !expected.eq_ignore_ascii_case(&actual) {
        bail!(
            "{}",
            t!(
                "cmd.upgrade.msg.checksum_mismatch",
                asset = asset,
                expected = expected,
                actual = actual
            )
        );
    }

    let tmp = tempfile::tempdir()?;
    let archive_path = tmp.path().join(&asset);
    std::fs::write(&archive_path, &archive)?;
    extract(&archive_path, tmp.path())?;
    let new_bin = tmp.path().join(binary_name());
    if !new_bin.is_file() {
        bail!(
            "{}",
            t!(
                "cmd.upgrade.msg.archive_missing_binary",
                asset = asset,
                binary = binary_name()
            )
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new_bin, std::fs::Permissions::from_mode(0o755))?;
    }

    self_replace::self_replace(&new_bin).context("replacing the funcspec binary")?;
    Ok(())
}

/// Extract with the system `tar`. GNU tar handles the Linux .tar.gz; bsdtar
/// (macOS, and Windows 10+ as System32\tar.exe) also reads .zip.
fn extract(archive: &Path, into: &Path) -> Result<()> {
    let tar = if cfg!(windows) {
        std::env::var_os("SystemRoot")
            .map(|r| PathBuf::from(r).join("System32").join("tar.exe"))
            .filter(|p| p.is_file())
            .unwrap_or_else(|| PathBuf::from("tar"))
    } else {
        PathBuf::from("tar")
    };
    let status = Command::new(&tar)
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(into)
        .status()
        .with_context(|| format!("running {} to extract the archive", tar.display()))?;
    if !status.success() {
        bail!("extracting {} failed ({status})", archive.display());
    }
    Ok(())
}

/// Fail early, with a useful hint, if we cannot replace the binary.
fn ensure_writable(dir: &Path, exe: &Path) -> Result<()> {
    match tempfile::Builder::new()
        .prefix(".funcspec-upgrade-")
        .tempfile_in(dir)
    {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            let hint = if cfg!(windows) {
                t!("cmd.upgrade.msg.hint_admin").to_string()
            } else {
                t!("cmd.upgrade.msg.hint_sudo", exe = exe.display()).to_string()
            };
            bail!(
                "{}",
                t!(
                    "cmd.upgrade.msg.no_permission",
                    dir = dir.display(),
                    hint = hint
                )
            )
        }
        Err(e) => Err(e).with_context(|| format!("cannot write to {}", dir.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every upgrade string must exist in every shipped locale (not merely
    /// fall back to English), with all placeholders substituted.
    #[test]
    fn upgrade_strings_translated_in_every_locale() {
        const HELP: &[&str] = &[
            "about",
            "long_about",
            "check",
            "yes",
            "force",
            "to",
            "brew",
            "cargo",
            "script",
            "json",
        ];
        const MSG: &[&str] = &[
            "method_brew",
            "method_cargo",
            "method_script",
            "invalid_to",
            "brew_no_to",
            "available",
            "up_to_date",
            "already_up_to_date",
            "ahead",
            "plan_download",
            "installed_via",
            "mismatch",
            "will_run",
            "confirm_upgrade",
            "confirm_downgrade",
            "confirm_reinstall",
            "need_yes",
            "cancelled",
            "downloading",
            "installed",
            "tool_not_found",
            "tool_failed",
            "no_platform_asset",
            "checksum_missing",
            "checksum_mismatch",
            "archive_missing_binary",
            "no_permission",
            "hint_sudo",
            "hint_admin",
            "notice",
        ];
        let locales = rust_i18n::available_locales!();
        assert_eq!(locales.len(), 10, "expected 10 locales, got {locales:?}");
        let keys = HELP
            .iter()
            .map(|k| format!("cmd.upgrade.{k}"))
            .chain(MSG.iter().map(|k| format!("cmd.upgrade.msg.{k}")));
        for key in keys {
            for locale in &locales {
                let s = t!(
                    &key,
                    locale = locale,
                    to = "X",
                    latest = "X",
                    current = "X",
                    asset = "X",
                    path = "X",
                    method = "X",
                    detected = "X",
                    action = "X",
                    version = "X",
                    program = "X",
                    command = "X",
                    status = "X",
                    target = "X",
                    expected = "X",
                    actual = "X",
                    binary = "X",
                    dir = "X",
                    hint = "X",
                    exe = "X"
                );
                // Ask the backend directly: t! would fall back to English.
                assert!(
                    crate::_RUST_I18N_BACKEND.translate(locale, &key).is_some(),
                    "{locale}: missing {key}"
                );
                assert!(
                    !s.contains("%{"),
                    "{locale}: unfilled placeholder in {key}: {s}"
                );
            }
        }
    }

    #[test]
    fn detects_homebrew_paths() {
        for p in [
            "/opt/homebrew/Cellar/funcspec/0.2.55/bin/funcspec",
            "/usr/local/Cellar/funcspec/0.2.55/bin/funcspec",
            "/home/linuxbrew/.linuxbrew/Cellar/funcspec/0.2.55/bin/funcspec",
            "/home/me/.linuxbrew/bin/funcspec",
        ] {
            assert_eq!(detect_method(Path::new(p), &None), Method::Brew, "{p}");
        }
    }

    #[test]
    fn detects_cargo_bin() {
        let bin = Some(PathBuf::from("/home/me/.cargo/bin"));
        assert_eq!(
            detect_method(Path::new("/home/me/.cargo/bin/funcspec"), &bin),
            Method::Cargo
        );
        // Not directly inside cargo's bin dir.
        assert_eq!(
            detect_method(Path::new("/home/me/.cargo/bin/sub/funcspec"), &bin),
            Method::Script
        );
    }

    #[test]
    fn everything_else_is_script() {
        let bin = Some(PathBuf::from("/home/me/.cargo/bin"));
        for p in ["/usr/local/bin/funcspec", "/home/me/.local/bin/funcspec"] {
            assert_eq!(detect_method(Path::new(p), &bin), Method::Script, "{p}");
        }
    }

    #[test]
    fn asset_names_match_release_workflow() {
        assert_eq!(
            asset_name("0.2.55", "x86_64-unknown-linux-musl"),
            "funcspec-v0.2.55-x86_64-unknown-linux-musl.tar.gz"
        );
        assert_eq!(
            asset_name("0.2.55", "aarch64-apple-darwin"),
            "funcspec-v0.2.55-aarch64-apple-darwin.zip"
        );
        assert_eq!(
            asset_name("0.2.55", "x86_64-pc-windows-msvc"),
            "funcspec-v0.2.55-x86_64-pc-windows-msvc.zip"
        );
    }

    #[test]
    fn finds_checksums() {
        let sums = "aaa  funcspec-v1.0.0-x86_64-apple-darwin.zip\n\
                    bbb  funcspec-v1.0.0-x86_64-unknown-linux-gnu.tar.gz\n\
                    ccc *funcspec-v1.0.0-x86_64-unknown-linux-musl.tar.gz\n";
        assert_eq!(
            find_checksum(sums, "funcspec-v1.0.0-x86_64-unknown-linux-gnu.tar.gz"),
            Some("bbb")
        );
        assert_eq!(
            find_checksum(sums, "funcspec-v1.0.0-x86_64-unknown-linux-musl.tar.gz"),
            Some("ccc")
        );
        // No prefix/suffix matches.
        assert_eq!(find_checksum(sums, "x86_64-apple-darwin.zip"), None);
    }

    #[test]
    fn cargo_args_pin_version() {
        assert_eq!(
            cargo_args(Some("0.2.54")),
            [
                "install",
                "funcspec-cli",
                "--locked",
                "--force",
                "--version",
                "0.2.54"
            ]
        );
        assert!(!cargo_args(None).contains(&"--version".to_string()));
    }

    #[test]
    fn method_group_is_exclusive() {
        let r = build_command().try_get_matches_from(["upgrade", "--brew", "--script"]);
        assert!(r.is_err());
        let m = build_command()
            .try_get_matches_from(["upgrade", "--cargo", "--to", "v0.2.54"])
            .unwrap();
        let a = from_arg_matches(&m);
        assert_eq!(a.method, Some(Method::Cargo));
        assert_eq!(a.to.as_deref(), Some("0.2.54"));
    }
}
