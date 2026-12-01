use anyhow::Result;
use colored::Colorize;
use funcspec_client::models::ReleaseVersion;
use rust_i18n::t;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn build_command() -> clap::Command {
    clap::Command::new("version")
        .about(t!("cmd.version.about").to_string())
        .subcommand(
            clap::Command::new("assign")
                .about("Add a spec item to a release version (by semver e.g. 0.2.0, or id)")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Target release version: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("item")
                        .long("item")
                        .num_args(1..)
                        .value_delimiter(',')
                        .required(true)
                        .help(
                            "Spec item permalink(s) or id(s) to add (comma-separated, e.g. T-414)",
                        ),
                ),
        )
        .subcommand(
            clap::Command::new("unassign")
                .about("Remove a spec item from a release version (by semver or id)")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("item")
                        .long("item")
                        .required(true)
                        .help("Spec item permalink or id to remove (e.g. T-414)"),
                ),
        )
        .subcommand(
            clap::Command::new("list")
                .about("List all release versions with item counts")
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("show")
                .about("Show a release version + member items with a state/status rollup")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version: semver (0.1.0) or id"),
                )
                .arg(
                    clap::Arg::new("deprecated")
                        .long("deprecated")
                        .action(clap::ArgAction::SetTrue)
                        .help("Include out-of-scope (deprecated) member items"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("diff")
                .about("Compare two release versions (added/removed/shared members)")
                .arg(
                    clap::Arg::new("from")
                        .required(true)
                        .help("Base version: semver (0.1.0) or id"),
                )
                .arg(
                    clap::Arg::new("to")
                        .required(true)
                        .help("Other version: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("clone")
                .about("Clone a release version into a new one (copies member items)")
                .arg(
                    clap::Arg::new("source")
                        .required(true)
                        .help("Source version to clone from: semver (0.1.0) or id"),
                )
                .arg(
                    clap::Arg::new("semver")
                        .long("semver")
                        .required(true)
                        .help("Semver for the new version (e.g. 0.2.0)"),
                )
                .arg(
                    clap::Arg::new("name")
                        .long("name")
                        .help("Name for the new version"),
                )
                .arg(
                    clap::Arg::new("description")
                        .long("description")
                        .help("Description for the new version"),
                )
                .arg(
                    clap::Arg::new("branch")
                        .long("branch")
                        .help("Code branch for the new version"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("create")
                .about("Create a new release version from scratch")
                .arg(
                    clap::Arg::new("semver_pos")
                        .value_name("SEMVER")
                        .help("Semver for the new version, positional (e.g. 0.2.0)"),
                )
                .arg(
                    clap::Arg::new("semver")
                        .long("semver")
                        .help("Semver for the new version (alias for the positional SEMVER)"),
                )
                .arg(
                    clap::Arg::new("name")
                        .long("name")
                        .help("Human-friendly display name (e.g. \"Public Launch\")"),
                )
                .arg(
                    clap::Arg::new("description")
                        .long("description")
                        .help("Description for the new version"),
                )
                .arg(
                    clap::Arg::new("branch")
                        .long("branch")
                        .help("Code branch for the new version"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("update")
                .about("Update a release version's metadata (only supplied fields change)")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version to update: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("semver")
                        .long("semver")
                        .help("New semver (e.g. 0.2.1)"),
                )
                .arg(clap::Arg::new("name").long("name").help("New display name"))
                .arg(
                    clap::Arg::new("description")
                        .long("description")
                        .help("New description"),
                )
                .arg(
                    clap::Arg::new("branch")
                        .long("branch")
                        .help("New code branch"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("transition")
                .about("Step a version's lifecycle: planned -> in_progress -> shipped")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("lifecycle_state")
                        .required(true)
                        .value_parser(["planned", "in_progress", "shipped"])
                        .help("Target lifecycle state: planned | in_progress | shipped"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("move")
                .about("Reorder a member item within a release version (ordered membership)")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("item")
                        .long("item")
                        .required(true)
                        .help("Spec item permalink or id to move (e.g. T-414)"),
                )
                .arg(
                    clap::Arg::new("position")
                        .long("position")
                        .required(true)
                        .value_parser(clap::value_parser!(i64))
                        .help("New 1-based position within the version"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("delete")
                .about("Delete a release version (member items are NOT deleted)")
                .arg(
                    clap::Arg::new("release_version")
                        .required(true)
                        .help("Release version to delete: semver (0.2.0) or id"),
                )
                .arg(
                    clap::Arg::new("yes")
                        .long("yes")
                        .short('y')
                        .action(clap::ArgAction::SetTrue)
                        .help("Skip confirmation"),
                ),
        )
}

pub async fn dispatch(
    matches: &clap::ArgMatches,
    format: crate::output::OutputFormat,
) -> Result<()> {
    // Global --format json (or the piped-stdout default) counts as json for the
    // read subcommands below, in addition to each subcommand's own --json flag.
    let global_json = matches!(format.resolve(), crate::output::OutputFormat::Json);
    match matches.subcommand() {
        Some(("assign", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let items: Vec<String> = m
                .get_many::<String>("item")
                .map(|v| v.cloned().collect())
                .unwrap_or_default();
            let (client, project_id) = crate::context::client_and_project().await?;
            client
                .add_items_to_version(project_id, &version, &items)
                .await?;
            println!("Added {} to release version {}", items.join(", "), version);
            Ok(())
        }
        Some(("unassign", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let item = m.get_one::<String>("item").unwrap().clone();
            let (client, project_id) = crate::context::client_and_project().await?;
            client
                .remove_item_from_version(project_id, &version, &item)
                .await?;
            println!("Removed {} from release version {}", item, version);
            Ok(())
        }
        Some(("list", m)) => {
            let json = m.get_flag("json") || global_json;
            let (client, project_id) = crate::context::client_and_project().await?;
            let versions = client.list_versions(project_id).await?;
            print_version_list(&versions, json);
            Ok(())
        }
        Some(("show", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let deprecated = m.get_flag("deprecated");
            let json = m.get_flag("json") || global_json;
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client.get_version(project_id, &version, deprecated).await?;
            print_version_show(&v, json);
            Ok(())
        }
        Some(("diff", m)) => {
            let from = m.get_one::<String>("from").unwrap().clone();
            let to = m.get_one::<String>("to").unwrap().clone();
            let json = m.get_flag("json");
            let (client, project_id) = crate::context::client_and_project().await?;
            let diff = client.diff_versions(project_id, &from, &to).await?;
            print_version_diff(&diff, json);
            Ok(())
        }
        Some(("clone", m)) => {
            let source = m.get_one::<String>("source").unwrap().clone();
            let semver = m.get_one::<String>("semver").unwrap().clone();
            let name = m.get_one::<String>("name").cloned();
            let description = m.get_one::<String>("description").cloned();
            let branch = m.get_one::<String>("branch").cloned();
            let json = m.get_flag("json");
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client
                .clone_version(
                    project_id,
                    &source,
                    &semver,
                    name.as_deref(),
                    description.as_deref(),
                    branch.as_deref(),
                )
                .await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "Cloned {} -> new version {} ({} items)",
                    source,
                    v.attributes.semver,
                    v.attributes.items.len()
                );
            }
            Ok(())
        }
        Some(("create", m)) => {
            let semver = m
                .get_one::<String>("semver_pos")
                .or_else(|| m.get_one::<String>("semver"))
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "Missing semver: pass it positionally (version create 0.2.0) or via --semver 0.2.0"
                    )
                })?
                .clone();
            // The server requires a non-blank name. --name LOOKS optional in
            // --help but a blank name is rejected; auto-derive it from the
            // semver when omitted so `version create --semver X` just works.
            let name = m
                .get_one::<String>("name")
                .cloned()
                .or_else(|| Some(semver.clone()));
            let description = m.get_one::<String>("description").cloned();
            let branch = m.get_one::<String>("branch").cloned();
            let json = m.get_flag("json");
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client
                .create_version(
                    project_id,
                    &semver,
                    name.as_deref(),
                    description.as_deref(),
                    branch.as_deref(),
                )
                .await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "Created release version {} ({})",
                    v.attributes.semver,
                    v.attributes.name.as_deref().unwrap_or("")
                );
            }
            Ok(())
        }
        Some(("update", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let semver = m.get_one::<String>("semver").cloned();
            let name = m.get_one::<String>("name").cloned();
            let description = m.get_one::<String>("description").cloned();
            let branch = m.get_one::<String>("branch").cloned();
            let json = m.get_flag("json");
            if semver.is_none() && name.is_none() && description.is_none() && branch.is_none() {
                anyhow::bail!(
                    "Nothing to update: pass at least one of --semver / --name / --description / --branch"
                );
            }
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client
                .update_version(
                    project_id,
                    &version,
                    semver.as_deref(),
                    name.as_deref(),
                    description.as_deref(),
                    branch.as_deref(),
                )
                .await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("Updated release version {}", v.attributes.semver);
            }
            Ok(())
        }
        Some(("transition", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let lifecycle_state = m.get_one::<String>("lifecycle_state").unwrap().clone();
            let json = m.get_flag("json");
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client
                .transition_version(project_id, &version, &lifecycle_state)
                .await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "Release version {} -> lifecycle {}",
                    v.attributes.semver,
                    v.attributes.lifecycle_state.as_deref().unwrap_or("-")
                );
            }
            Ok(())
        }
        Some(("move", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let item = m.get_one::<String>("item").unwrap().clone();
            let position = *m.get_one::<i64>("position").unwrap();
            let json = m.get_flag("json");
            let (client, project_id) = crate::context::client_and_project().await?;
            let v = client
                .move_item_in_version(project_id, &version, &item, position)
                .await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "Moved {} to position {} in release version {}",
                    item, position, v.attributes.semver
                );
            }
            Ok(())
        }
        Some(("delete", m)) => {
            let version = m.get_one::<String>("release_version").unwrap().clone();
            let yes = m.get_flag("yes");
            if !yes {
                anyhow::bail!(
                    "Refusing to delete version {version} without --yes (member items are kept)"
                );
            }
            let (client, project_id) = crate::context::client_and_project().await?;
            client.delete_version(project_id, &version).await?;
            println!("Deleted release version {version}");
            Ok(())
        }
        _ => run(),
    }
}

/// Print a version diff (added/removed/shared).
fn print_version_diff(diff: &funcspec_client::models::VersionDiff, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(diff).unwrap_or_default());
        return;
    }
    let side = |s: &funcspec_client::models::VersionDiffSide| {
        s.semver
            .clone()
            .unwrap_or_else(|| s.id.map(|i| i.to_string()).unwrap_or_else(|| "?".into()))
    };
    println!(
        "{} {} -> {}",
        "Version diff:".bold(),
        side(&diff.from).cyan(),
        side(&diff.to).cyan()
    );
    let block = |label: &str, items: &[funcspec_client::models::VersionDiffItem]| {
        println!("\n  {} ({})", label, items.len());
        for it in items {
            println!(
                "    {:8} {}",
                it.permalink.clone().unwrap_or_default(),
                it.title.clone().unwrap_or_default()
            );
        }
    };
    block(&"Added".green().to_string(), &diff.added);
    block(&"Removed".red().to_string(), &diff.removed);
    block(&"Shared".dimmed().to_string(), &diff.changed);
}

/// Order for rollup display.
const STATES: [&str; 4] = ["inbox", "draft", "accepted", "integrated"];
const IMPLS: [&str; 5] = [
    "not_started",
    "in_progress",
    "implemented",
    "verified",
    "released",
];

fn print_version_list(versions: &[ReleaseVersion], json: bool) {
    if json {
        let rows: Vec<serde_json::Value> = versions
            .iter()
            .map(|v| {
                let a = &v.attributes;
                serde_json::json!({
                    "id": v.id,
                    "semver": a.semver,
                    "name": a.name,
                    "lifecycle_state": a.lifecycle_state,
                    "branch": a.branch,
                    "item_count": a.item_count,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).unwrap_or_default()
        );
        return;
    }
    if versions.is_empty() {
        println!("No release versions.");
        return;
    }
    for v in versions {
        let a = &v.attributes;
        println!(
            "  {:10} {:12} items={:<4} branch={} {}",
            a.semver.cyan().bold(),
            a.lifecycle_state.as_deref().unwrap_or("-"),
            a.item_count.unwrap_or(0),
            a.branch.as_deref().unwrap_or("-"),
            a.name.as_deref().unwrap_or(""),
        );
    }
}

fn print_version_show(v: &ReleaseVersion, json: bool) {
    let a = &v.attributes;
    let items = &a.items;
    let total = items.len();

    // Rollups
    let mut by_state: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut by_impl: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for it in items {
        *by_state.entry(it.state.as_str()).or_insert(0) += 1;
        *by_impl
            .entry(it.implementation_status.as_str())
            .or_insert(0) += 1;
    }
    // Implementation %: implemented + verified + released, over total.
    let built = items
        .iter()
        .filter(|i| {
            matches!(
                i.implementation_status.as_str(),
                "implemented" | "verified" | "released"
            )
        })
        .count();
    let pct = if total > 0 {
        (built as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    if json {
        let by_state_json: serde_json::Map<String, serde_json::Value> = STATES
            .iter()
            .map(|k| {
                (
                    (*k).to_string(),
                    serde_json::json!(by_state.get(*k).copied().unwrap_or(0)),
                )
            })
            .collect();
        let by_impl_json: serde_json::Map<String, serde_json::Value> = IMPLS
            .iter()
            .map(|k| {
                (
                    (*k).to_string(),
                    serde_json::json!(by_impl.get(*k).copied().unwrap_or(0)),
                )
            })
            .collect();
        let out = serde_json::json!({
            "id": v.id,
            "semver": a.semver,
            "name": a.name,
            "lifecycle_state": a.lifecycle_state,
            "branch": a.branch,
            "item_count": total,
            "implementation_pct": (pct * 10.0).round() / 10.0,
            "by_state": by_state_json,
            "by_implementation": by_impl_json,
            "items": items.iter().map(|i| serde_json::json!({
                "permalink": i.permalink,
                "type_of": i.type_of,
                "state": i.state,
                "implementation_status": i.implementation_status,
                "deprecated": i.deprecated,
                "title": i.title,
            })).collect::<Vec<_>>(),
        });
        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
        return;
    }

    println!(
        "{} {}  ({} items, {:.1}% implemented)",
        "Release".bold(),
        a.semver.cyan().bold(),
        total,
        pct
    );
    if let Some(n) = a.name.as_deref().filter(|s| !s.is_empty()) {
        println!("  {} {}", "name:".bold(), n);
    }
    println!(
        "  {} {}   {} {}",
        "lifecycle:".bold(),
        a.lifecycle_state.as_deref().unwrap_or("-"),
        "branch:".bold(),
        a.branch.as_deref().unwrap_or("-"),
    );
    print!("  {} ", "by state:".bold());
    for st in STATES {
        print!("{}={} ", st, by_state.get(st).copied().unwrap_or(0));
    }
    println!();
    print!("  {} ", "by impl: ".bold());
    for im in IMPLS {
        print!("{}={} ", im, by_impl.get(im).copied().unwrap_or(0));
    }
    println!();
}
const PKG_NAME: &str = env!("CARGO_PKG_NAME");

/// Build-time details recorded by build.rs.
const GIT_COMMIT: &str = env!("FUNCSPEC_GIT_COMMIT");
const BUILD_DATE: &str = env!("FUNCSPEC_BUILD_DATE");
const RUSTC_VERSION: &str = env!("FUNCSPEC_RUSTC_VERSION");
const TARGET: &str = env!("FUNCSPEC_TARGET");

pub fn run() -> Result<()> {
    println!("{PKG_NAME} {VERSION}");
    println!("Commit: {GIT_COMMIT} (built {BUILD_DATE})");
    println!("Rust:   {RUSTC_VERSION}");
    println!("Target: {TARGET}");
    if let Some(host) = configured_host() {
        println!("Host:   {host}");
    } else {
        println!("Host:   (not configured — run `funcspec auth login`)");
    }
    Ok(())
}

fn configured_host() -> Option<String> {
    // Check env var first
    if let Ok(h) = std::env::var("FUNCSPEC_HOST") {
        return Some(h);
    }
    // Try loading from config
    crate::config::Config::load()
        .ok()
        .and_then(|c| c.active_profile())
        .map(|p| p.host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_string_is_semver() {
        // Just verify it's set and non-empty
        assert!(!VERSION.is_empty());
        // Should look like major.minor.patch
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3);
    }

    #[test]
    fn build_info_is_embedded() {
        // build.rs always sets these; "unknown" only if the tool is missing.
        let date: Vec<&str> = BUILD_DATE.split('-').collect();
        assert_eq!(date.len(), 3, "BUILD_DATE {BUILD_DATE:?}");
        assert_eq!(date[0].len(), 4);
        assert!(!GIT_COMMIT.is_empty());
        assert!(RUSTC_VERSION.split('.').count() >= 3, "{RUSTC_VERSION:?}");
        assert!(!TARGET.is_empty());
    }

    #[test]
    fn version_run_succeeds() {
        // Should not panic
        run().unwrap();
    }
}
