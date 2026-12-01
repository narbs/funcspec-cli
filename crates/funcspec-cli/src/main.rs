use funcspec_cli::cli::build_cli;
use funcspec_cli::commands;
use funcspec_cli::context;
use funcspec_cli::output::OutputFormat;
use funcspec_cli::update_check;

use anyhow::Result;
use colored::Colorize;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[tokio::main]
async fn main() {
    reset_sigpipe();

    // Initialise locale: FUNCSPEC_LANG > LANG > "en"
    let raw_locale = std::env::var("FUNCSPEC_LANG")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_else(|_| "en".to_string());
    let locale = raw_locale
        .split(['.', '@'])
        .next()
        .unwrap_or("en")
        .replace('_', "-");
    rust_i18n::set_locale(&locale);

    let matches = build_cli().get_matches();

    // Initialise tracing based on verbosity flags
    let filter = if matches.get_flag("debug") {
        EnvFilter::new("debug")
    } else if matches.get_flag("verbose") {
        EnvFilter::new("info")
    } else {
        EnvFilter::from_default_env().add_directive(tracing::Level::WARN.into())
    };

    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stderr))
        .with(filter)
        .init();

    let format = matches
        .get_one::<OutputFormat>("format")
        .copied()
        .unwrap_or_default();

    let project = matches.get_one::<String>("project").cloned();
    context::set_project_override(project);

    let timeout = matches.get_one::<u64>("timeout").copied();
    context::set_timeout_override(timeout);

    let profile = matches.get_one::<String>("profile").cloned();
    context::set_profile_override(profile);

    // Passive "new version available" notice: refresh the 24h cache in the
    // background while the command runs, then print one line to stderr.
    let notice = wants_update_notice(&matches, format)
        .then(|| tokio::spawn(update_check::refresh_cache_quietly()));

    if let Err(err) = run(matches, format).await {
        eprintln!("{} {err:#}", "error:".red().bold());
        std::process::exit(1);
    }

    if let Some(task) = notice {
        // Don't hold up a finished command for long waiting on GitHub.
        let _ = tokio::time::timeout(std::time::Duration::from_millis(500), task).await;
        if let Some(line) = update_check::take_notice() {
            eprintln!("{}", line.dimmed());
        }
    }
}

/// The notice is for people at a terminal: never for JSON output, pipes,
/// CI, or commands that already deal with versions themselves.
fn wants_update_notice(matches: &clap::ArgMatches, format: OutputFormat) -> bool {
    let skip = matches!(
        matches.subcommand_name(),
        None | Some("upgrade" | "doctor" | "completion" | "help")
    );
    !skip && !matches!(format.resolve(), OutputFormat::Json) && update_check::notice_enabled()
}

async fn run(matches: clap::ArgMatches, format: OutputFormat) -> Result<()> {
    match matches.subcommand() {
        Some(("ai", sub)) => commands::ai::dispatch(sub).await,
        Some(("auth", sub)) => commands::auth::dispatch(sub).await,
        Some(("config", sub)) => commands::config::dispatch(sub).await,
        Some(("projects", sub)) => commands::projects::dispatch(sub, format).await,
        Some(("items", sub)) => commands::items::dispatch(sub, format).await,
        Some(("edges", sub)) => commands::edges::dispatch(sub, format).await,
        Some(("instructions", sub)) => {
            let args = commands::instructions::from_arg_matches(sub);
            commands::instructions::run(args, format).await
        }
        Some(("onboard", sub)) => {
            let args = commands::onboard::from_arg_matches(sub);
            commands::onboard::run(args).await
        }
        Some(("doctor", sub)) => {
            let args = commands::doctor::from_arg_matches(sub);
            commands::doctor::run(args).await
        }
        Some(("drift", sub)) => {
            let args = commands::drift::from_arg_matches(sub);
            commands::drift::run(args, format).await
        }
        Some(("search", sub)) => {
            let args = commands::search::from_arg_matches(sub);
            commands::search::run(args, format).await
        }
        Some(("stats" | "status", sub)) => {
            let args = commands::stats::from_arg_matches(sub);
            commands::stats::run(args, format).await
        }
        Some(("usage", sub)) => commands::usage::dispatch(sub, format).await,
        Some(("export", sub)) => {
            let args = commands::export::from_arg_matches(sub);
            commands::export::run(args, format).await
        }
        Some(("import", sub)) => {
            let args = commands::import::from_arg_matches(sub);
            commands::import::run(args).await
        }
        Some(("run", sub)) => commands::runs::dispatch(sub, format).await,
        Some(("repo", sub)) => commands::repo::dispatch(sub, format).await,
        Some(("snapshots", sub)) => commands::snapshots::dispatch(sub, format).await,
        Some(("view", sub)) => {
            let args = commands::view::from_arg_matches(sub);
            commands::view::run(args).await
        }
        Some(("version", sub)) => commands::version::dispatch(sub, format).await,
        Some(("upgrade", sub)) => {
            let args = commands::upgrade::from_arg_matches(sub);
            commands::upgrade::run(args, format).await
        }
        Some(("completion", sub)) => {
            let shell = sub
                .get_one::<clap_complete::Shell>("shell")
                .copied()
                .unwrap();
            let mut cmd = build_cli();
            clap_complete::generate(shell, &mut cmd, "funcspec", &mut std::io::stdout());
            Ok(())
        }
        _ => {
            build_cli().print_help().ok();
            Ok(())
        }
    }
}

/// Restore the default SIGPIPE disposition so that writing to a closed pipe
/// (e.g. `funcspec version | head -1`) terminates the process quietly, like
/// other Unix tools, instead of making `println!` panic with "Broken pipe".
/// The Rust runtime ignores SIGPIPE by default, and with `panic = "abort"` in
/// the release profile that panic becomes a SIGABRT core dump.
#[cfg(unix)]
fn reset_sigpipe() {
    // SAFETY: SIG_DFL is a valid disposition for SIGPIPE, and this runs at the
    // start of main before any output is written.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn reset_sigpipe() {}
