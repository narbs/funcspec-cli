//! Build-time information embedded in the binary:
//! - FUNCSPEC_TARGET: target triple, so `funcspec upgrade` downloads the
//!   release archive built for the same platform (e.g. musl vs gnu on Linux).
//! - FUNCSPEC_RUSTC_VERSION, FUNCSPEC_GIT_COMMIT, FUNCSPEC_BUILD_DATE: shown
//!   by `funcspec version`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=FUNCSPEC_TARGET={target}");
    println!("cargo:rustc-env=FUNCSPEC_RUSTC_VERSION={}", rustc_version());
    println!("cargo:rustc-env=FUNCSPEC_GIT_COMMIT={}", git_commit());
    println!("cargo:rustc-env=FUNCSPEC_BUILD_DATE={}", build_date());

    println!("cargo:rerun-if-changed=build.rs");
    // Locale YAML is embedded by rust_i18n::i18n!; rebuild when it changes.
    println!("cargo:rerun-if-changed=locales");
    for var in [
        "FUNCSPEC_BUILD_COMMIT",
        "SOURCE_DATE_EPOCH",
        "GITHUB_SHA",
        "GIT_DIR",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
}

fn run(cmd: &str, args: &[&str], dir: &Path) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .current_dir(dir)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into()))
}

/// "1.99.1" from "rustc 1.99.1 (5f94df478 2026-08-27) (...)".
fn rustc_version() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    run(&rustc, &["--version"], &manifest_dir())
        .and_then(|v| v.split_whitespace().nth(1).map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

fn short(sha: &str) -> String {
    sha.chars().take(12).collect()
}

/// Commit the binary was built from, first match wins:
/// 1. FUNCSPEC_BUILD_COMMIT (explicit override)
/// 2. .cargo_vcs_info.json, written by cargo into published crates — checked
///    before git so a crate unpacked under ~/.cargo never reports some
///    unrelated enclosing repository
/// 3. git, for local and native CI builds ("-dirty" if tracked files changed)
/// 4. GITHUB_SHA, for `cross` builds whose container has no usable git
fn git_commit() -> String {
    if let Ok(c) = std::env::var("FUNCSPEC_BUILD_COMMIT")
        && !c.trim().is_empty()
    {
        return c.trim().to_string();
    }
    let dir = manifest_dir();
    if let Some(c) = vcs_info_commit(&dir) {
        return c;
    }
    if let Some(sha) = run("git", &["rev-parse", "HEAD"], &dir) {
        watch_git(&dir);
        let dirty = run(
            "git",
            &[
                "--no-optional-locks",
                "status",
                "--porcelain",
                "--untracked-files=no",
            ],
            &dir,
        )
        .is_some_and(|s| !s.is_empty());
        return format!("{}{}", short(&sha), if dirty { "-dirty" } else { "" });
    }
    if let Ok(sha) = std::env::var("GITHUB_SHA")
        && !sha.trim().is_empty()
    {
        return short(sha.trim());
    }
    "unknown".into()
}

/// Read {"git":{"sha1":"…","dirty":true?}} without a JSON dependency.
fn vcs_info_commit(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(".cargo_vcs_info.json")).ok()?;
    let rest = &text[text.find("\"sha1\"")? + 6..];
    let rest = &rest[rest.find('"')? + 1..];
    let sha = &rest[..rest.find('"')?];
    let dirty = text.contains("\"dirty\": true") || text.contains("\"dirty\":true");
    Some(format!(
        "{}{}",
        short(sha),
        if dirty { "-dirty" } else { "" }
    ))
}

/// Re-run when HEAD moves (checkout, commit) or the index changes.
fn watch_git(dir: &Path) {
    let Some(git_dir) = run("git", &["rev-parse", "--absolute-git-dir"], dir) else {
        return;
    };
    let git_dir = PathBuf::from(git_dir);
    let mut paths = vec![
        git_dir.join("HEAD"),
        git_dir.join("index"),
        git_dir.join("packed-refs"),
    ];
    if let Some(r) = run("git", &["symbolic-ref", "-q", "HEAD"], dir) {
        paths.push(git_dir.join(r));
    }
    for p in paths.into_iter().filter(|p| p.exists()) {
        println!("cargo:rerun-if-changed={}", p.display());
    }
}

/// UTC build date (YYYY-MM-DD); honours SOURCE_DATE_EPOCH for reproducible builds.
fn build_date() -> String {
    let secs = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0)
        });
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970-01-01 → (year, month, day). Howard Hinnant's algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}
