use std::io::IsTerminal;

use anyhow::{Context, Result};
use console::style;
use funcspec_client::FuncspecClient;
use rust_i18n::t;

use crate::config::{API_KEY_ENV, Config, KeySource, Profile, env_api_key};

pub enum AuthCmd {
    Login {
        host: String,
        key: Option<String>,
        profile: String,
    },
    Logout {
        profile: String,
        all: bool,
    },
    Status,
}

pub fn build_command() -> clap::Command {
    clap::Command::new("auth")
        .about(t!("cmd.auth.about").to_string())
        .arg_required_else_help(true)
        .subcommand(
            clap::Command::new("login")
                .about(t!("cmd.auth.login.about").to_string())
                .arg(
                    clap::Arg::new("host")
                        .long("host")
                        .default_value("https://funcspec.net")
                        .help(t!("cmd.auth.login.host").to_string()),
                )
                .arg(
                    clap::Arg::new("key")
                        .long("key")
                        .help(t!("cmd.auth.login.key").to_string()),
                )
                .arg(
                    clap::Arg::new("profile")
                        .long("profile")
                        .default_value("default")
                        .help(t!("cmd.auth.login.profile").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("logout")
                .about(t!("cmd.auth.logout.about").to_string())
                .arg(
                    clap::Arg::new("profile")
                        .long("profile")
                        .default_value("default")
                        .help(t!("cmd.auth.logout.profile").to_string()),
                )
                .arg(
                    clap::Arg::new("all")
                        .long("all")
                        .action(clap::ArgAction::SetTrue)
                        .conflicts_with("profile")
                        .help(t!("cmd.auth.logout.all").to_string()),
                ),
        )
        .subcommand(clap::Command::new("status").about(t!("cmd.auth.status.about").to_string()))
}

pub async fn dispatch(matches: &clap::ArgMatches) -> Result<()> {
    let cmd = match matches.subcommand() {
        Some(("login", m)) => AuthCmd::Login {
            host: m.get_one::<String>("host").unwrap().clone(),
            key: m.get_one::<String>("key").cloned(),
            profile: m.get_one::<String>("profile").unwrap().clone(),
        },
        Some(("logout", m)) => AuthCmd::Logout {
            profile: m.get_one::<String>("profile").unwrap().clone(),
            all: m.get_flag("all"),
        },
        Some(("status", _)) => AuthCmd::Status,
        _ => {
            build_command().print_help().ok();
            return Ok(());
        }
    };
    run(cmd).await
}

pub async fn run(cmd: AuthCmd) -> Result<()> {
    match cmd {
        AuthCmd::Login { host, key, profile } => {
            // `--key` wins. Otherwise prompt when interactive, so a stale
            // FUNCSPEC_API_KEY can't silently block a fresh login. Fall back to
            // the env var only for non-interactive use (CI, scripts).
            let mut key_from_env = false;
            let api_key = match key {
                Some(k) => k,
                None if std::io::stdin().is_terminal() => {
                    eprint!("API key: ");
                    rpassword::read_password()
                        .context("Failed to read API key. Pass --key or set FUNCSPEC_API_KEY.")?
                }
                None => match env_api_key() {
                    Some(k) => {
                        eprintln!("Using API key from {API_KEY_ENV}");
                        key_from_env = true;
                        k
                    }
                    None => anyhow::bail!("No API key provided. Pass --key or set {API_KEY_ENV}."),
                },
            };

            eprint!("Validating... ");
            let client = FuncspecClient::new(&host, &api_key)?;
            match client.validate_auth().await {
                Ok(user) => {
                    eprintln!("{}", style("✓").green().bold());
                    eprintln!("Authenticated — {}", style(&user.name).cyan());
                }
                Err(e) => {
                    eprintln!("{}", style("✗").red().bold());
                    // Still save if it was a 404 on auth endpoint (endpoint might not exist yet)
                    // but fail on auth errors
                    if matches!(e, funcspec_client::Error::Auth(_)) {
                        if key_from_env {
                            eprintln!(
                                "{} the key came from {API_KEY_ENV}; update it or run {} and log in again",
                                style("hint:").cyan().bold(),
                                style(format!("unset {API_KEY_ENV}")).cyan()
                            );
                        }
                        return Err(e.into());
                    }
                    eprintln!(
                        "{} Could not validate: {e}",
                        style("warning:").yellow().bold()
                    );
                }
            }

            let mut config = Config::load()?;
            config.profiles.insert(
                profile.clone(),
                Profile {
                    host,
                    api_key,
                    default_project: None,
                },
            );
            config.active_profile = profile.clone();
            config.save()?;

            eprintln!(
                "Saved profile {} to {}",
                style(&profile).cyan(),
                Config::config_path()?.display()
            );
            if env_api_key().is_some_and(|k| k != config.profiles[&profile].api_key) {
                eprintln!(
                    "{} {API_KEY_ENV} is set in your environment and overrides the saved key \
                     for every command. Run {} (and remove it from your shell profile) to use this profile.",
                    style("warning:").yellow().bold(),
                    style(format!("unset {API_KEY_ENV}")).cyan()
                );
            }
            Ok(())
        }

        AuthCmd::Logout { all: true, .. } => {
            let mut config = Config::load()?;
            let removed = config.profiles.len();
            if removed > 0 {
                config.profiles.clear();
                config.active_profile = "default".into();
                config.save()?;
            }
            eprintln!(
                "Removed {removed} profile(s) from {}",
                Config::config_path()?.display()
            );
            warn_env_key_still_set();
            Ok(())
        }

        AuthCmd::Logout {
            profile,
            all: false,
        } => {
            let mut config = Config::load()?;
            if config.profiles.remove(&profile).is_some() {
                // If we removed the active profile, clear it
                if config.active_profile == profile {
                    config.active_profile = config
                        .profiles
                        .keys()
                        .next()
                        .cloned()
                        .unwrap_or_else(|| "default".into());
                }
                config.save()?;
                eprintln!("Removed profile {}", style(&profile).cyan());
            } else {
                eprintln!(
                    "Profile {} not found in {}",
                    style(&profile).yellow(),
                    Config::config_path()?.display()
                );
            }
            warn_env_key_still_set();
            Ok(())
        }

        AuthCmd::Status => {
            let config = Config::load()?;
            let config_path = Config::config_path()?;
            let source = config.api_key_source();
            match config.active_profile() {
                Some(profile) => {
                    let saved = config.profiles.contains_key(&config.active_profile);
                    let note = if saved {
                        ""
                    } else {
                        " (not saved; from environment)"
                    };
                    eprintln!(
                        "Profile:  {}{note}",
                        style(&config.active_profile).cyan().bold()
                    );
                    eprintln!("Host:     {}", profile.host);
                    let masked = mask_key(&profile.api_key);
                    eprintln!("API key:  {masked}");
                    let source_desc = match &source {
                        Some(KeySource::Env) => format!("{API_KEY_ENV} env var"),
                        _ => "config file".to_string(),
                    };
                    eprintln!("Source:   {source_desc}");
                    let exists = if config_path.exists() {
                        ""
                    } else {
                        " (not found)"
                    };
                    eprintln!("Config:   {}{exists}", config_path.display());
                    if let Some(ref proj) = profile.default_project {
                        eprintln!("Project:  {proj}");
                    }

                    eprint!("Status:   ");
                    let client = FuncspecClient::new(&profile.host, &profile.api_key)?;
                    match client.validate_auth().await {
                        Ok(user) => {
                            eprintln!("{} — {}", style("authenticated").green(), user.name,)
                        }
                        Err(e) => {
                            eprintln!("{} {e}", style("error:").red());
                            if source == Some(KeySource::Env)
                                && matches!(e, funcspec_client::Error::Auth(_))
                            {
                                eprintln!(
                                    "{} the key comes from {API_KEY_ENV}; update it or run {} and then {}",
                                    style("hint:").cyan().bold(),
                                    style(format!("unset {API_KEY_ENV}")).cyan(),
                                    style("funcspec auth login").cyan()
                                );
                            }
                        }
                    }
                }
                None => {
                    eprintln!(
                        "Not logged in. Run {} to connect.",
                        style("funcspec auth login").cyan()
                    );
                }
            }
            Ok(())
        }
    }
}

/// After a logout, the env var still authenticates every command — say so.
fn warn_env_key_still_set() {
    if env_api_key().is_some() {
        eprintln!(
            "{} {API_KEY_ENV} is still set, so commands will keep authenticating with it. \
             Run {} (and remove it from your shell profile) to fully log out.",
            style("warning:").yellow().bold(),
            style(format!("unset {API_KEY_ENV}")).cyan()
        );
    }
}

fn mask_key(key: &str) -> String {
    if key.len() <= 8 {
        "*".repeat(key.len())
    } else {
        format!("{}…{}", &key[..4], &key[key.len() - 4..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn mask_key_short() {
        assert_eq!(mask_key("abc"), "***");
    }

    #[test]
    fn mask_key_long() {
        let key = "abcdefghijklmnop";
        let masked = mask_key(key);
        assert!(masked.starts_with("abcd"));
        assert!(masked.ends_with("mnop"));
        assert!(masked.contains('…'));
    }

    #[test]
    fn build_command_login_parses_defaults() {
        let _env = EnvGuard::unset(&["FUNCSPEC_API_KEY"]);
        let cmd = build_command();
        let m = cmd.try_get_matches_from(["auth", "login"]).unwrap();
        let sub = m.subcommand_matches("login").unwrap();
        assert_eq!(
            sub.get_one::<String>("host").unwrap(),
            "https://funcspec.net"
        );
        assert_eq!(sub.get_one::<String>("profile").unwrap(), "default");
        assert!(sub.get_one::<String>("key").is_none());
    }

    #[test]
    fn build_command_login_parses_custom() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from([
                "auth",
                "login",
                "--host",
                "https://self.host",
                "--profile",
                "work",
            ])
            .unwrap();
        let sub = m.subcommand_matches("login").unwrap();
        assert_eq!(sub.get_one::<String>("host").unwrap(), "https://self.host");
        assert_eq!(sub.get_one::<String>("profile").unwrap(), "work");
    }

    #[test]
    fn build_command_logout_default_profile() {
        let cmd = build_command();
        let m = cmd.try_get_matches_from(["auth", "logout"]).unwrap();
        let sub = m.subcommand_matches("logout").unwrap();
        assert_eq!(sub.get_one::<String>("profile").unwrap(), "default");
        assert!(!sub.get_flag("all"));
    }

    #[test]
    fn build_command_login_ignores_env_key() {
        let _env = EnvGuard::unset(&["FUNCSPEC_API_KEY"]);
        unsafe { std::env::set_var("FUNCSPEC_API_KEY", "stale") };
        let m = build_command()
            .try_get_matches_from(["auth", "login"])
            .unwrap();
        let sub = m.subcommand_matches("login").unwrap();
        // The env var must not pre-fill --key; login decides how to use it.
        assert!(sub.get_one::<String>("key").is_none());
    }

    #[test]
    fn build_command_logout_all() {
        let m = build_command()
            .try_get_matches_from(["auth", "logout", "--all"])
            .unwrap();
        assert!(m.subcommand_matches("logout").unwrap().get_flag("all"));
    }

    #[test]
    fn build_command_logout_all_conflicts_with_profile() {
        let r = build_command().try_get_matches_from(["auth", "logout", "--all", "--profile", "x"]);
        assert!(r.is_err());
    }
}
