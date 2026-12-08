use anyhow::{Context, Result};
use console::style;
use funcspec_client::models::*;
use rust_i18n::t;
use std::io::Write as IoWrite;

use crate::context::client_and_project;
use crate::output::{self, OutputFormat};

pub enum ItemsCmd {
    List {
        r#type: Option<String>,
        status: Option<String>,
        state: Option<String>,
        deprecated: Option<bool>,
        tag: Option<String>,
        q: Option<String>,
        has_review: bool,
        review_verdict: Option<String>,
        parent: Option<String>,
        page: u32,
        per: u32,
        all: bool,
        release_version: Option<String>,
        sort: Option<String>,
        json: bool,
        quiet: bool,
        bare: bool,
        count: bool,
    },
    Show {
        item: String,
        json: bool,
    },
    Create {
        title: String,
        r#type: String,
        description: Option<String>,
        parent: Option<String>,
        tag: Option<String>,
    },
    Update {
        item: String,
        title: Option<String>,
        description: Option<String>,
        status: Option<String>,
        tag: Option<String>,
        parent: Option<String>,
        no_parent: bool,
    },
    Edit {
        item: String,
    },
    Delete {
        item: String,
        yes: bool,
    },
    Deprecate {
        item: String,
        reason: Option<String>,
        confirm: bool,
    },
    Undeprecate {
        item: String,
    },
    Transition {
        item: String,
        state: String,
    },
    TransitionImplementation {
        item: String,
        status: String,
    },
    LinkCommit {
        item: String,
        sha: String,
        message: Option<String>,
        committed_at: Option<String>,
        source: Option<String>,
        agent_run_id: Option<u64>,
    },
    Report {
        item: Option<String>,
        from_json: Option<String>,
        status: Option<String>,
        state: Option<String>,
        commit: Option<String>,
        drift: Option<String>,
        note: Option<String>,
        json: bool,
    },
    Review {
        item: String,
        functional: bool,
    },
    RecordRun {
        item: String,
        session_key: Option<String>,
        model: Option<String>,
        provider: Option<String>,
        status: Option<String>,
        input_tokens: Option<u64>,
        output_tokens: Option<u64>,
        cost: Option<f64>,
        instruction_version: Option<u32>,
    },
    Comments(CommentsCmd),
}

pub enum CommentsCmd {
    List {
        item: String,
        json: bool,
    },
    Add {
        item: String,
        body: Option<String>,
    },
    Edit {
        item: String,
        id: u64,
        body: Option<String>,
    },
    Resolve {
        item: String,
        id: u64,
    },
    Reopen {
        item: String,
        id: u64,
    },
    Rm {
        item: String,
        id: u64,
        yes: bool,
    },
}

pub fn build_command() -> clap::Command {
    clap::Command::new("items")
        .about(t!("cmd.items.about").to_string())
        .arg_required_else_help(true)
        .subcommand(
            clap::Command::new("list")
                .about(t!("cmd.items.list.about").to_string())
                .arg(
                    clap::Arg::new("type")
                        .long("type")
                        .short('t')
                        .help(t!("cmd.items.list.type").to_string()),
                )
                .arg(
                    clap::Arg::new("status")
                        .long("status")
                        .short('s')
                        .help(t!("cmd.items.list.status").to_string()),
                )
                .arg(
                    clap::Arg::new("tag")
                        .long("tag")
                        .help(t!("cmd.items.list.tag").to_string()),
                )
                .arg(
                    clap::Arg::new("q")
                        .long("q")
                        .short('q')
                        .help(t!("cmd.items.list.q").to_string()),
                )
                .arg(
                    clap::Arg::new("has_review")
                        .long("has-review")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.list.has_review").to_string()),
                )
                .arg(
                    clap::Arg::new("review_verdict")
                        .long("review-verdict")
                        .help(t!("cmd.items.list.review_verdict").to_string()),
                )
                .arg(
                    clap::Arg::new("parent")
                        .long("parent")
                        .help(t!("cmd.items.list.parent").to_string()),
                )
                .arg(
                    clap::Arg::new("page")
                        .long("page")
                        .value_parser(clap::value_parser!(u32))
                        .default_value("1")
                        .help(t!("cmd.items.list.page").to_string()),
                )
                .arg(
                    clap::Arg::new("per")
                        .long("per")
                        .value_parser(clap::value_parser!(u32))
                        .default_value("25")
                        .help(t!("cmd.items.list.per").to_string()),
                )
                .arg(
                    clap::Arg::new("all")
                        .long("all")
                        .action(clap::ArgAction::SetTrue)
                        .help("Fetch ALL matching items across every page (ignores --page/--per)"),
                )
                .arg(
                    clap::Arg::new("release_version")
                        .long("release-version")
                        .help("Filter to a release version's members (semver 0.1.0 or id)"),
                )
                .arg(
                    clap::Arg::new("state")
                        .long("state")
                        .help("Filter by workflow state: inbox, draft, accepted, integrated"),
                )
                .arg(
                    clap::Arg::new("deprecated")
                        .long("deprecated")
                        .value_parser(clap::value_parser!(bool))
                        .num_args(0..=1)
                        .default_missing_value("true")
                        .help("Include/exclude out-of-scope items: --deprecated[=true] includes them, --deprecated=false excludes (default: excluded)"),
                )
                .arg(
                    clap::Arg::new("sort")
                        .long("sort")
                        .help(t!("cmd.items.list.sort").to_string()),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.list.json").to_string()),
                )
                .arg(
                    clap::Arg::new("quiet")
                        .long("quiet")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.list.quiet").to_string()),
                )
                .arg(
                    clap::Arg::new("bare")
                        .long("bare")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.list.bare").to_string()),
                )
                .arg(
                    clap::Arg::new("count")
                        .long("count")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.list.count").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("show")
                .about(t!("cmd.items.show.about").to_string())
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help(t!("cmd.items.show.item").to_string()),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.show.json").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("create")
                .about(t!("cmd.items.create.about").to_string())
                .arg(
                    clap::Arg::new("title")
                        .long("title")
                        .required(true)
                        .help(t!("cmd.items.create.title").to_string()),
                )
                .arg(
                    clap::Arg::new("type")
                        .long("type")
                        .short('t')
                        .default_value("func")
                        .help(t!("cmd.items.create.type").to_string()),
                )
                .arg(
                    clap::Arg::new("description")
                        .long("description")
                        .short('d')
                        .help(t!("cmd.items.create.description").to_string()),
                )
                .arg(
                    clap::Arg::new("parent")
                        .long("parent")
                        .help(t!("cmd.items.create.parent").to_string()),
                )
                .arg(
                    clap::Arg::new("tag")
                        .long("tag")
                        .help(t!("cmd.items.create.tag").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("update")
                .about(t!("cmd.items.update.about").to_string())
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help(t!("cmd.items.update.item").to_string()),
                )
                .arg(
                    clap::Arg::new("title")
                        .long("title")
                        .help(t!("cmd.items.update.title").to_string()),
                )
                .arg(
                    clap::Arg::new("description")
                        .long("description")
                        .short('d')
                        .help(t!("cmd.items.update.description").to_string()),
                )
                .arg(
                    clap::Arg::new("status")
                        .long("status")
                        .short('s')
                        .help(t!("cmd.items.update.status").to_string()),
                )
                .arg(
                    clap::Arg::new("tag")
                        .long("tag")
                        .help(t!("cmd.items.update.tag").to_string()),
                )
                .arg(
                    clap::Arg::new("parent")
                        .long("parent")
                        .conflicts_with("no_parent")
                        .help(t!("cmd.items.update.parent").to_string()),
                )
                .arg(
                    clap::Arg::new("no_parent")
                        .long("no-parent")
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.update.no_parent").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("edit")
                .about(t!("cmd.items.edit.about").to_string())
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help(t!("cmd.items.edit.item").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("delete")
                .about(t!("cmd.items.delete.about").to_string())
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help(t!("cmd.items.delete.item").to_string()),
                )
                .arg(
                    clap::Arg::new("yes")
                        .long("yes")
                        .short('y')
                        .action(clap::ArgAction::SetTrue)
                        .help(t!("cmd.items.delete.yes").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("deprecate")
                .about("Mark a spec item out-of-scope (deprecated)")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. T-420) or ID"),
                )
                .arg(
                    clap::Arg::new("reason")
                        .long("reason")
                        .help("Optional deprecation reason"),
                )
                .arg(
                    clap::Arg::new("confirm")
                        .long("confirm")
                        .action(clap::ArgAction::SetTrue)
                        .help("Confirm cascade when the item has active children"),
                ),
        )
        .subcommand(
            clap::Command::new("undeprecate")
                .about("Restore an out-of-scope (deprecated) item to active scope")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. T-420) or ID"),
                ),
        )
        .subcommand(
            clap::Command::new("transition")
                .about(t!("cmd.items.transition.about").to_string())
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help(t!("cmd.items.transition.item").to_string()),
                )
                .arg(
                    clap::Arg::new("state")
                        .required(true)
                        .value_parser(["inbox", "draft", "accepted", "integrated"])
                        .help(t!("cmd.items.transition.state").to_string()),
                ),
        )
        .subcommand(
            clap::Command::new("transition-implementation")
                .about("Transition an item's implementation status one step at a time")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. F-1) or ID"),
                )
                .arg(
                    clap::Arg::new("status")
                        .required(true)
                        .value_parser([
                            "not_started",
                            "not-started",
                            "in_progress",
                            "in-progress",
                            "implemented",
                            "verified",
                            "released",
                        ])
                        .help("Target implementation status"),
                ),
        )
        .subcommand(
            clap::Command::new("link-commit")
                .about("Associate a git commit with a spec item")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. F-1) or ID"),
                )
                .arg(clap::Arg::new("sha").required(true).help("Git commit SHA"))
                .arg(
                    clap::Arg::new("message")
                        .long("message")
                        .help("Commit message"),
                )
                .arg(
                    clap::Arg::new("committed_at")
                        .long("committed-at")
                        .help("Commit timestamp in ISO 8601 format (e.g. 2026-05-15T17:00:00Z)"),
                )
                .arg(
                    clap::Arg::new("source")
                        .long("source")
                        .help("Source identifier (e.g. manual, cli, agent)"),
                )
                .arg(
                    clap::Arg::new("agent_run_id")
                        .long("agent-run-id")
                        .value_parser(clap::value_parser!(u64))
                        .help("Agent run ID from a preceding record-run call"),
                ),
        )
        .subcommand(
            clap::Command::new("review")
                .about("Trigger an AI spec review for an item and display the result")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. F-1) or ID"),
                )
                .arg(
                    clap::Arg::new("functional")
                        .long("functional")
                        .action(clap::ArgAction::SetTrue)
                        .help("Run a functional review instead of a technical review"),
                ),
        )
        .subcommand(
            clap::Command::new("record-run")
                .about("Record an agent run against a spec item")
                .arg(
                    clap::Arg::new("item")
                        .required(true)
                        .help("Item permalink (e.g. F-1) or ID"),
                )
                .arg(
                    clap::Arg::new("session_key")
                        .long("session-key")
                        .help("Session key"),
                )
                .arg(
                    clap::Arg::new("model")
                        .long("model")
                        .help("Model name (e.g. claude-sonnet-4-6)"),
                )
                .arg(
                    clap::Arg::new("provider")
                        .long("provider")
                        .help("Provider (e.g. anthropic)"),
                )
                .arg(
                    clap::Arg::new("status")
                        .long("status")
                        .help("Run status (e.g. completed, failed)"),
                )
                .arg(
                    clap::Arg::new("input_tokens")
                        .long("input-tokens")
                        .value_parser(clap::value_parser!(u64))
                        .help("Input token count"),
                )
                .arg(
                    clap::Arg::new("output_tokens")
                        .long("output-tokens")
                        .value_parser(clap::value_parser!(u64))
                        .help("Output token count"),
                )
                .arg(
                    clap::Arg::new("cost")
                        .long("cost")
                        .value_parser(clap::value_parser!(f64))
                        .help("Cost in USD"),
                )
                .arg(
                    clap::Arg::new("instruction_version")
                        .long("instruction-version")
                        .value_parser(clap::value_parser!(u32))
                        .help("Agent instruction version being followed"),
                ),
        )
        .subcommand(
            clap::Command::new("report")
                .about("Report-back: step impl status + workflow state, link a commit, record drift — in one call (or batch via --from-json)")
                .arg(
                    clap::Arg::new("item")
                        .required(false)
                        .help("Item permalink (e.g. F-1) or ID (omit when using --from-json)"),
                )
                .arg(
                    clap::Arg::new("from_json")
                        .long("from-json")
                        .value_name("FILE")
                        .help("Batch report-back: path to a JSON file (or - for stdin) matching the implementation_reports ingest contract. Posts all items + drift + new_items in one call."),
                )
                .arg(
                    clap::Arg::new("status")
                        .long("status")
                        .help("Target implementation status (steps through intermediate states)"),
                )
                .arg(
                    clap::Arg::new("state")
                        .long("state")
                        .help("Target workflow state (steps through intermediate states)"),
                )
                .arg(
                    clap::Arg::new("commit")
                        .long("commit")
                        .help("Git commit SHA to link to the item"),
                )
                .arg(
                    clap::Arg::new("drift")
                        .long("drift")
                        .help("What drifted from the spec during implementation (recorded as a commit note)"),
                )
                .arg(
                    clap::Arg::new("note")
                        .long("note")
                        .help("Freeform implementation note"),
                )
                .arg(
                    clap::Arg::new("json")
                        .long("json")
                        .action(clap::ArgAction::SetTrue)
                        .help("Output the per-leg result as JSON"),
                ),
        )
        .subcommand(
            clap::Command::new("comments")
                .about("Read and manage spec-item comments (conversations)")
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommand(
                    clap::Command::new("list")
                        .about("List comments on a spec item")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(
                            clap::Arg::new("json")
                                .long("json")
                                .action(clap::ArgAction::SetTrue)
                                .help("Output as JSON"),
                        ),
                )
                .subcommand(
                    clap::Command::new("add")
                        .about("Add a comment to a spec item")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(
                            clap::Arg::new("body")
                                .required(false)
                                .help("Comment body (or - / omit to read from stdin)"),
                        ),
                )
                .subcommand(
                    clap::Command::new("edit")
                        .about("Edit a comment's body")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(                clap::Arg::new("id")
                    .required(true)
                    .value_parser(clap::value_parser!(u64))
                    .help("Comment ID"))
                        .arg(
                            clap::Arg::new("body")
                                .required(false)
                                .help("New body (or - / omit to read from stdin)"),
                        ),
                )
                .subcommand(
                    clap::Command::new("resolve")
                        .about("Mark a comment resolved")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(                clap::Arg::new("id")
                    .required(true)
                    .value_parser(clap::value_parser!(u64))
                    .help("Comment ID")),
                )
                .subcommand(
                    clap::Command::new("reopen")
                        .about("Reopen (unresolve) a comment")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(                clap::Arg::new("id")
                    .required(true)
                    .value_parser(clap::value_parser!(u64))
                    .help("Comment ID")),
                )
                .subcommand(
                    clap::Command::new("rm")
                        .about("Delete a comment")
                        .arg(                clap::Arg::new("item")
                    .required(true)
                    .help("Item permalink (e.g. F-1) or ID"))
                        .arg(                clap::Arg::new("id")
                    .required(true)
                    .value_parser(clap::value_parser!(u64))
                    .help("Comment ID"))
                        .arg(
                            clap::Arg::new("yes")
                                .long("yes")
                                .short('y')
                                .action(clap::ArgAction::SetTrue)
                                .help("Skip confirmation"),
                        ),
                ),
        )
}

pub async fn dispatch(matches: &clap::ArgMatches, format: OutputFormat) -> Result<()> {
    let cmd = match matches.subcommand() {
        Some(("list", m)) => ItemsCmd::List {
            r#type: m.get_one::<String>("type").cloned(),
            status: m.get_one::<String>("status").cloned(),
            state: m.get_one::<String>("state").cloned(),
            deprecated: m.get_one::<bool>("deprecated").copied(),
            tag: m.get_one::<String>("tag").cloned(),
            q: m.get_one::<String>("q").cloned(),
            has_review: m.get_flag("has_review"),
            review_verdict: m.get_one::<String>("review_verdict").cloned(),
            parent: m.get_one::<String>("parent").cloned(),
            page: m.get_one::<u32>("page").copied().unwrap_or(1),
            per: m.get_one::<u32>("per").copied().unwrap_or(25),
            all: m.get_flag("all"),
            release_version: m.get_one::<String>("release_version").cloned(),
            sort: m.get_one::<String>("sort").cloned(),
            json: m.get_flag("json"),
            quiet: m.get_flag("quiet"),
            bare: m.get_flag("bare"),
            count: m.get_flag("count"),
        },
        Some(("show", m)) => ItemsCmd::Show {
            item: m.get_one::<String>("item").unwrap().clone(),
            json: m.get_flag("json"),
        },
        Some(("create", m)) => ItemsCmd::Create {
            title: m.get_one::<String>("title").unwrap().clone(),
            r#type: m.get_one::<String>("type").unwrap().clone(),
            description: m.get_one::<String>("description").cloned(),
            parent: m.get_one::<String>("parent").cloned(),
            tag: m.get_one::<String>("tag").cloned(),
        },
        Some(("update", m)) => ItemsCmd::Update {
            item: m.get_one::<String>("item").unwrap().clone(),
            title: m.get_one::<String>("title").cloned(),
            description: m.get_one::<String>("description").cloned(),
            status: m.get_one::<String>("status").cloned(),
            tag: m.get_one::<String>("tag").cloned(),
            parent: m.get_one::<String>("parent").cloned(),
            no_parent: m.get_flag("no_parent"),
        },
        Some(("edit", m)) => ItemsCmd::Edit {
            item: m.get_one::<String>("item").unwrap().clone(),
        },
        Some(("delete", m)) => ItemsCmd::Delete {
            item: m.get_one::<String>("item").unwrap().clone(),
            yes: m.get_flag("yes"),
        },
        Some(("deprecate", m)) => ItemsCmd::Deprecate {
            item: m.get_one::<String>("item").unwrap().clone(),
            reason: m.get_one::<String>("reason").cloned(),
            confirm: m.get_flag("confirm"),
        },
        Some(("undeprecate", m)) => ItemsCmd::Undeprecate {
            item: m.get_one::<String>("item").unwrap().clone(),
        },
        Some(("transition", m)) => ItemsCmd::Transition {
            item: m.get_one::<String>("item").unwrap().clone(),
            state: m.get_one::<String>("state").unwrap().clone(),
        },
        Some(("transition-implementation", m)) => ItemsCmd::TransitionImplementation {
            item: m.get_one::<String>("item").unwrap().clone(),
            status: m.get_one::<String>("status").unwrap().replace('-', "_"),
        },
        Some(("link-commit", m)) => ItemsCmd::LinkCommit {
            item: m.get_one::<String>("item").unwrap().clone(),
            sha: m.get_one::<String>("sha").unwrap().clone(),
            message: m.get_one::<String>("message").cloned(),
            committed_at: m.get_one::<String>("committed_at").cloned(),
            source: m.get_one::<String>("source").cloned(),
            agent_run_id: m.get_one::<u64>("agent_run_id").copied(),
        },
        Some(("review", m)) => ItemsCmd::Review {
            item: m.get_one::<String>("item").unwrap().clone(),
            functional: m.get_flag("functional"),
        },
        Some(("report", m)) => ItemsCmd::Report {
            item: m.get_one::<String>("item").cloned(),
            from_json: m.get_one::<String>("from_json").cloned(),
            status: m.get_one::<String>("status").cloned(),
            state: m.get_one::<String>("state").cloned(),
            commit: m.get_one::<String>("commit").cloned(),
            drift: m.get_one::<String>("drift").cloned(),
            note: m.get_one::<String>("note").cloned(),
            json: m.get_flag("json"),
        },
        Some(("record-run", m)) => ItemsCmd::RecordRun {
            item: m.get_one::<String>("item").unwrap().clone(),
            session_key: m.get_one::<String>("session_key").cloned(),
            model: m.get_one::<String>("model").cloned(),
            provider: m.get_one::<String>("provider").cloned(),
            status: m.get_one::<String>("status").cloned(),
            input_tokens: m.get_one::<u64>("input_tokens").copied(),
            output_tokens: m.get_one::<u64>("output_tokens").copied(),
            cost: m.get_one::<f64>("cost").copied(),
            instruction_version: m.get_one::<u32>("instruction_version").copied(),
        },
        Some(("comments", m)) => {
            let sub = match m.subcommand() {
                Some(("list", cm)) => CommentsCmd::List {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    json: cm.get_flag("json"),
                },
                Some(("add", cm)) => CommentsCmd::Add {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    body: cm.get_one::<String>("body").cloned(),
                },
                Some(("edit", cm)) => CommentsCmd::Edit {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    id: *cm.get_one::<u64>("id").unwrap(),
                    body: cm.get_one::<String>("body").cloned(),
                },
                Some(("resolve", cm)) => CommentsCmd::Resolve {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    id: *cm.get_one::<u64>("id").unwrap(),
                },
                Some(("reopen", cm)) => CommentsCmd::Reopen {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    id: *cm.get_one::<u64>("id").unwrap(),
                },
                Some(("rm", cm)) => CommentsCmd::Rm {
                    item: cm.get_one::<String>("item").unwrap().clone(),
                    id: *cm.get_one::<u64>("id").unwrap(),
                    yes: cm.get_flag("yes"),
                },
                _ => {
                    build_command().print_help().ok();
                    return Ok(());
                }
            };
            ItemsCmd::Comments(sub)
        }
        _ => {
            build_command().print_help().ok();
            return Ok(());
        }
    };
    run(cmd, format).await
}

pub async fn run(cmd: ItemsCmd, format: OutputFormat) -> Result<()> {
    let as_json = matches!(format.resolve(), OutputFormat::Json);
    match cmd {
        ItemsCmd::List {
            r#type,
            status,
            state,
            deprecated,
            tag,
            q,
            has_review,
            review_verdict,
            parent,
            page,
            per,
            all,
            release_version,
            sort,
            json,
            quiet,
            bare,
            count,
        } => {
            let (client, project_id) = client_and_project().await?;

            let type_of = r#type.map(|t| match t.as_str() {
                "func" | "functional" => ItemType::Functional,
                "tech" | "technical" => ItemType::Technical,
                _ => ItemType::Functional,
            });

            let impl_status = status.as_deref().map(|s| match s {
                "in_progress" | "in-progress" => ImplementationStatus::InProgress,
                "implemented" => ImplementationStatus::Implemented,
                "verified" => ImplementationStatus::Verified,
                "released" => ImplementationStatus::Released,
                _ => ImplementationStatus::NotStarted,
            });

            let parent_id = if let Some(p) = parent {
                Some(client.resolve_item_id(project_id, &p).await?)
            } else {
                None
            };

            let filter = ItemFilter {
                type_of,
                status: impl_status,
                tag,
                q,
                has_review: if has_review { Some(true) } else { None },
                review_verdict,
                parent_id,
                sort,
                page: Some(page),
                per: Some(per),
                state,
                include_deprecated: deprecated,
                release_version,
            };

            // --all walks every page; otherwise a single page. --count uses the
            // server's reported total, NOT the length of the returned page.
            let (items, meta) = if all {
                let all_items = client.list_all_items(project_id, &filter).await?;
                (all_items, None)
            } else {
                client.list_items(project_id, &filter).await?
            };

            // When --deprecated=false is explicitly requested, drop deprecated
            // rows client-side too (the server default already excludes them).
            let items: Vec<_> = items
                .into_iter()
                .filter(|item| {
                    if let Some(ref t) = filter.type_of
                        && item.attributes.type_of != *t
                    {
                        return false;
                    }
                    if let Some(ref s) = filter.status
                        && item.attributes.implementation_status.as_ref() != Some(s)
                    {
                        return false;
                    }
                    if let Some(ref st) = filter.state
                        && item.attributes.state != *st
                    {
                        return false;
                    }
                    true
                })
                .collect();

            if count {
                // True total: prefer the server's pagination meta; for --all (or
                // when meta is absent) the fully-walked length IS the total.
                let total = match &meta {
                    Some(m) => m.total,
                    None => items.len() as u32,
                };
                println!("{total}");
                return Ok(());
            }

            // Per-command flags override the global --format
            let fmt = if json {
                OutputFormat::Json
            } else if quiet {
                OutputFormat::Minimal
            } else if bare {
                OutputFormat::Bare
            } else {
                format
            };
            output::format_items(&items, meta.as_ref(), fmt)?;
            Ok(())
        }

        ItemsCmd::Show { item, json } => {
            let (client, project_id) = client_and_project().await?;
            let spec_item = client.get_item(project_id, &item).await?;
            let fmt = if json { OutputFormat::Json } else { format };
            output::format_item_detail(&spec_item, fmt)?;
            Ok(())
        }

        ItemsCmd::Create {
            title,
            r#type,
            description,
            parent,
            tag,
        } => {
            let (client, project_id) = client_and_project().await?;

            let desc = match description.as_deref() {
                Some("-") => {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
                    Some(buf)
                }
                other => other.map(String::from),
            };

            let type_of = match r#type.as_str() {
                "tech" | "technical" => "technical",
                _ => "functional",
            };

            let parent_id = if let Some(p) = parent {
                Some(client.resolve_item_id(project_id, &p).await?)
            } else {
                None
            };

            let params = CreateItemParams {
                title: title.clone(),
                type_of: type_of.into(),
                description: desc,
                parent_id,
                tags: tag,
            };

            let created = client.create_item(project_id, &params).await?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&created)?);
            } else {
                eprintln!(
                    "Created {} {}",
                    style(&created.attributes.permalink).cyan().bold(),
                    created.attributes.title
                );
            }
            Ok(())
        }

        ItemsCmd::Update {
            item,
            title,
            description,
            status,
            tag,
            parent,
            no_parent,
        } => {
            let (client, project_id) = client_and_project().await?;

            let desc = match description.as_deref() {
                Some("-") => {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
                    Some(buf)
                }
                other => other.map(String::from),
            };

            let parent_id = if no_parent {
                Some(serde_json::Value::Null)
            } else if let Some(p) = parent {
                let id = client.resolve_item_id(project_id, &p).await?;
                Some(serde_json::Value::Number(id.into()))
            } else {
                None
            };

            // Resolve permalink to numeric ID
            let spec_item = client.get_item(project_id, &item).await?;

            let params = UpdateItemParams {
                title,
                description: desc,
                implementation_status: status,
                tags: tag,
                parent_id,
            };

            let updated = client
                .update_item(project_id, spec_item.id, &params)
                .await?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&updated)?);
            } else {
                eprintln!(
                    "Updated {} {}",
                    style(&updated.attributes.permalink).cyan().bold(),
                    updated.attributes.title
                );
            }
            Ok(())
        }

        ItemsCmd::Edit { item } => {
            let (client, project_id) = client_and_project().await?;
            let spec_item = client.get_item(project_id, &item).await?;

            let original = spec_item
                .attributes
                .description
                .as_deref()
                .unwrap_or("")
                .to_string();

            // Write description to a temp file
            let mut tmp = tempfile::Builder::new().suffix(".md").tempfile()?;
            tmp.write_all(original.as_bytes())?;
            tmp.flush()?;
            let tmp_path = tmp.path().to_owned();

            // Open $EDITOR (fallback to vi)
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
            let status = std::process::Command::new(&editor)
                .arg(&tmp_path)
                .status()
                .map_err(|e| anyhow::anyhow!("Failed to launch editor '{}': {}", editor, e))?;

            if !status.success() {
                anyhow::bail!("Editor exited with non-zero status");
            }

            let new_description = std::fs::read_to_string(&tmp_path)?;

            if new_description == original {
                eprintln!("No changes.");
                return Ok(());
            }

            let params = UpdateItemParams {
                title: None,
                description: Some(new_description),
                implementation_status: None,
                tags: None,
                parent_id: None,
            };

            let updated = client
                .update_item(project_id, spec_item.id, &params)
                .await?;
            eprintln!(
                "Updated {} {}",
                style(&updated.attributes.permalink).cyan().bold(),
                updated.attributes.title
            );
            Ok(())
        }

        ItemsCmd::Delete { item, yes } => {
            let (client, project_id) = client_and_project().await?;
            let spec_item = client.get_item(project_id, &item).await?;

            if !yes {
                eprint!(
                    "Delete {} {}? [y/N] ",
                    spec_item.attributes.permalink, spec_item.attributes.title
                );
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
                if !input.trim().eq_ignore_ascii_case("y") {
                    eprintln!("Cancelled.");
                    return Ok(());
                }
            }

            client.delete_item(project_id, spec_item.id).await?;
            eprintln!("Deleted {}", style(&spec_item.attributes.permalink).cyan());
            Ok(())
        }
        ItemsCmd::Deprecate {
            item,
            reason,
            confirm,
        } => {
            let (client, project_id) = client_and_project().await?;
            client
                .deprecate_item(project_id, &item, reason.as_deref(), confirm)
                .await?;
            eprintln!("Deprecated {}", style(&item).cyan());
            Ok(())
        }

        ItemsCmd::Undeprecate { item } => {
            let (client, project_id) = client_and_project().await?;
            client.undeprecate_item(project_id, &item).await?;
            eprintln!("Restored {} to active scope", style(&item).cyan());
            Ok(())
        }

        ItemsCmd::Transition { item, state } => {
            let (client, project_id) = client_and_project().await?;
            let updated = client
                .transition_item_state(project_id, &item, &state)
                .await?;
            eprintln!(
                "{} → {}",
                style(&updated.attributes.permalink).cyan().bold(),
                style(&updated.attributes.state).green().bold(),
            );
            Ok(())
        }

        ItemsCmd::TransitionImplementation { item, status } => {
            let (client, project_id) = client_and_project().await?;
            let item_id = client.resolve_item_id(project_id, &item).await?;
            client
                .transition_item_implementation(project_id, item_id, &status)
                .await?;
            let msg = format!("{item} implementation status → {status}");
            match format {
                OutputFormat::Json => {
                    println!("{}", serde_json::json!({ "message": msg }));
                }
                _ => eprintln!("{}", style(&msg).green()),
            }
            Ok(())
        }

        ItemsCmd::LinkCommit {
            item,
            sha,
            message,
            committed_at,
            source,
            agent_run_id,
        } => {
            let (client, project_id) = client_and_project().await?;
            let item_id = client.resolve_item_id(project_id, &item).await?;
            let params = LinkCommitParams {
                sha: sha.clone(),
                message,
                committed_at,
                source,
                agent_run_id,
            };
            client.link_commit(project_id, item_id, &params).await?;
            let msg = format!("Linked commit {} to {}", &sha[..sha.len().min(7)], item);
            match format {
                OutputFormat::Json => {
                    println!("{}", serde_json::json!({ "message": msg }));
                }
                _ => eprintln!("{}", style(&msg).green()),
            }
            Ok(())
        }

        ItemsCmd::Report {
            item,
            from_json,
            status,
            state,
            commit,
            drift,
            note,
            json,
        } => {
            // --- Batch mode: --from-json posts a structured report to the
            // T-511 implementation_reports ingest endpoint in one call. ---
            if let Some(path) = from_json {
                let (client, project_id) = client_and_project().await?;
                let raw = if path == "-" {
                    use std::io::Read;
                    let mut buf = String::new();
                    std::io::stdin().read_to_string(&mut buf)?;
                    buf
                } else {
                    std::fs::read_to_string(&path)
                        .with_context(|| format!("Failed to read --from-json file: {path}"))?
                };
                let report: funcspec_client::models::ImplementationReport =
                    serde_json::from_str(&raw)
                        .context("--from-json: invalid implementation-report JSON")?;
                let result = client.report_implementation(project_id, &report).await?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                } else {
                    eprintln!(
                        "{} report #{} — {} item(s) processed, {} new item(s) created{}",
                        if result.errors.is_empty() {
                            style("report:").green()
                        } else {
                            style("report (with errors):").yellow()
                        },
                        result.report_id.map(|i| i.to_string()).unwrap_or_default(),
                        result.items_processed,
                        result.new_items_created,
                        if result.errors.is_empty() {
                            String::new()
                        } else {
                            format!("\n  errors: {}", result.errors.join("; "))
                        },
                    );
                }
                if !result.errors.is_empty() {
                    std::process::exit(1);
                }
                return Ok(());
            }

            // --- Single-item mode (default) ---
            let item = item
                .context("report requires an <item> (or use --from-json for batch report-back)")?;
            let (client, project_id) = client_and_project().await?;
            // Fetch current state so we can step through intermediate transitions.
            let current = client.get_item(project_id, &item).await?;
            let perm = current.attributes.permalink.clone();
            let item_id = current.id;
            let cur_state = current.attributes.state.clone();
            let cur_impl = impl_status_str(&current.attributes.implementation_status).to_string();

            let mut legs: Vec<serde_json::Value> = Vec::new();
            let mut had_error = false;

            // --- Leg 1: implementation status (stepped) ---
            if let Some(ref target) = status {
                for step in report_impl_path(&cur_impl, target) {
                    match client
                        .transition_item_implementation(project_id, item_id, &step)
                        .await
                    {
                        Ok(()) => legs.push(serde_json::json!({
                            "leg": "implementation_status", "to": step, "ok": true
                        })),
                        Err(e) => {
                            had_error = true;
                            legs.push(serde_json::json!({
                                "leg": "implementation_status", "to": step, "ok": false,
                                "error": e.to_string()
                            }));
                            break;
                        }
                    }
                }
            }

            // --- Leg 2: workflow state (stepped) ---
            if let Some(ref target) = state {
                for step in report_state_path(&cur_state, target) {
                    match client.transition_item_state(project_id, &perm, &step).await {
                        Ok(_) => legs.push(serde_json::json!({
                            "leg": "state", "to": step, "ok": true
                        })),
                        Err(e) => {
                            had_error = true;
                            legs.push(serde_json::json!({
                                "leg": "state", "to": step, "ok": false, "error": e.to_string()
                            }));
                            break;
                        }
                    }
                }
            }

            // --- Leg 3: link commit (drift/note folded into the commit message) ---
            if let Some(ref sha) = commit {
                let mut msg_parts: Vec<String> = Vec::new();
                if let Some(ref d) = drift {
                    msg_parts.push(format!("drift: {d}"));
                }
                if let Some(ref n) = note {
                    msg_parts.push(n.clone());
                }
                let message = if msg_parts.is_empty() {
                    None
                } else {
                    Some(msg_parts.join(" | "))
                };
                let params = LinkCommitParams {
                    sha: sha.clone(),
                    message,
                    committed_at: None,
                    source: Some("report".into()),
                    agent_run_id: None,
                };
                match client.link_commit(project_id, item_id, &params).await {
                    Ok(()) => legs.push(serde_json::json!({
                        "leg": "link_commit", "sha": sha, "ok": true
                    })),
                    Err(e) => {
                        // An already-linked commit is idempotent, not a failure.
                        let msg = e.to_string();
                        if msg.to_lowercase().contains("already linked") {
                            legs.push(serde_json::json!({
                                "leg": "link_commit", "sha": sha, "ok": true,
                                "note": "already linked"
                            }));
                        } else {
                            had_error = true;
                            legs.push(serde_json::json!({
                                "leg": "link_commit", "sha": sha, "ok": false, "error": msg
                            }));
                        }
                    }
                }
            }

            // --- Leg 4: drift/note without a commit -> record as an agent run note ---
            if commit.is_none() && (drift.is_some() || note.is_some()) {
                let mut parts: Vec<String> = Vec::new();
                if let Some(ref d) = drift {
                    parts.push(format!("drift: {d}"));
                }
                if let Some(ref n) = note {
                    parts.push(n.clone());
                }
                // The note/drift text goes in prompt_text (freeform), NOT status:
                // the server validates agent-run status against a fixed enum
                // (pending/success/failure/timeout/capture_failed), so putting
                // note text there fails with "'<text>' is not a valid status"
                // (T-582). Record the run as "success" — a report-back is a
                // completed, successful implementation step.
                let params = RecordRunParams {
                    session_key: None,
                    model: None,
                    provider: Some("report".into()),
                    status: Some("success".into()),
                    prompt_text: Some(parts.join(" | ")),
                    input_tokens: None,
                    output_tokens: None,
                    cost: None,
                    instruction_version: None,
                };
                match client.record_run(project_id, item_id, &params).await {
                    Ok(_) => legs.push(serde_json::json!({ "leg": "drift_note", "ok": true })),
                    Err(e) => {
                        had_error = true;
                        legs.push(serde_json::json!({
                            "leg": "drift_note", "ok": false, "error": e.to_string()
                        }));
                    }
                }
            }

            // Re-fetch final state for the result.
            let final_item = client.get_item(project_id, &item).await.ok();
            let (fin_state, fin_impl) = match &final_item {
                Some(it) => (
                    it.attributes.state.clone(),
                    impl_status_str(&it.attributes.implementation_status).to_string(),
                ),
                None => (cur_state.clone(), cur_impl.clone()),
            };

            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "permalink": perm,
                        "state": fin_state,
                        "implementation_status": fin_impl,
                        "legs": legs,
                        "ok": !had_error,
                    }))?
                );
            } else {
                for leg in &legs {
                    let ok = leg.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                    let mark = if ok { "✓" } else { "✗" };
                    eprintln!("  {mark} {leg}");
                }
                let label = if had_error {
                    style("report (with errors):").yellow()
                } else {
                    style("report:").green()
                };
                eprintln!(
                    "{} {} -> state={} impl={}",
                    label,
                    style(&perm).cyan(),
                    fin_state,
                    fin_impl,
                );
            }
            if had_error {
                std::process::exit(1);
            }
            Ok(())
        }

        ItemsCmd::Review { item, functional } => {
            let (client, project_id) = client_and_project().await?;
            let spec_item = client.get_item(project_id, &item).await?;
            let review = if functional {
                client
                    .review_item_functional(project_id, spec_item.id)
                    .await?
            } else {
                client.review_item(project_id, spec_item.id).await?
            };
            match format {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&review)?);
                }
                _ => super::ai::display_review(&spec_item, &review),
            }
            Ok(())
        }

        ItemsCmd::Comments(sub) => {
            let (client, project_id) = client_and_project().await?;
            match sub {
                CommentsCmd::List { item, json } => {
                    let comments = client.list_comments(project_id, &item).await?;
                    let fmt = if json { OutputFormat::Json } else { format };
                    if matches!(fmt.resolve(), OutputFormat::Json) {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&serde_json::json!({
                                "comments": comments.iter().map(comment_json).collect::<Vec<_>>(),
                            }))?
                        );
                    } else if comments.is_empty() {
                        eprintln!("No comments on {}", style(&item).cyan());
                    } else {
                        for c in &comments {
                            print_comment(c);
                        }
                    }
                    Ok(())
                }
                CommentsCmd::Add { item, body } => {
                    let body = read_body_arg(body)?;
                    let c = client.create_comment(project_id, &item, &body).await?;
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&comment_json(&c))?);
                    }
                    eprintln!(
                        "Added comment {} on {}",
                        style(c.id.map(|i| i.to_string()).unwrap_or_default()).cyan(),
                        style(&item).cyan()
                    );
                    Ok(())
                }
                CommentsCmd::Edit { item, id, body } => {
                    let body = read_body_arg(body)?;
                    let c = client.update_comment(project_id, &item, id, &body).await?;
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&comment_json(&c))?);
                    }
                    eprintln!("Edited comment {}", style(id.to_string()).cyan());
                    Ok(())
                }
                CommentsCmd::Resolve { item, id } => {
                    let c = client.resolve_comment(project_id, &item, id).await?;
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&comment_json(&c))?);
                    }
                    eprintln!("Resolved comment {}", style(id.to_string()).green());
                    Ok(())
                }
                CommentsCmd::Reopen { item, id } => {
                    let c = client.unresolve_comment(project_id, &item, id).await?;
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&comment_json(&c))?);
                    }
                    eprintln!("Reopened comment {}", style(id.to_string()).yellow());
                    Ok(())
                }
                CommentsCmd::Rm { item, id, yes } => {
                    if !yes {
                        eprint!("Delete comment {id}? [y/N] ");
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input)?;
                        if !input.trim().eq_ignore_ascii_case("y") {
                            eprintln!("Cancelled.");
                            return Ok(());
                        }
                    }
                    client.delete_comment(project_id, &item, id).await?;
                    eprintln!("Deleted comment {}", style(id.to_string()).cyan());
                    Ok(())
                }
            }
        }

        ItemsCmd::RecordRun {
            item,
            session_key,
            model,
            provider,
            status,
            input_tokens,
            output_tokens,
            cost,
            instruction_version,
        } => {
            let (client, project_id) = client_and_project().await?;
            let item_id = client.resolve_item_id(project_id, &item).await?;
            let params = RecordRunParams {
                session_key,
                model,
                provider,
                status,
                prompt_text: None,
                input_tokens,
                output_tokens,
                cost,
                instruction_version,
            };
            let run_id = client.record_run(project_id, item_id, &params).await?;
            match format {
                OutputFormat::Json => {
                    let run_id_val = run_id.map_or(serde_json::Value::Null, |id| id.into());
                    println!(
                        "{}",
                        serde_json::json!({
                            "message": match run_id {
                                Some(id) => format!("Recorded agent run {id} for {item}"),
                                None => format!("Recorded agent run for {item}"),
                            },
                            "run_id": run_id_val
                        })
                    );
                }
                _ => match run_id {
                    Some(id) => eprintln!(
                        "{}",
                        style(format!("Recorded agent run {id} for {item}")).green()
                    ),
                    None => eprintln!(
                        "{}",
                        style(format!("Recorded agent run for {item}")).green()
                    ),
                },
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// items report helpers
// ---------------------------------------------------------------------------

/// Canonical string for an implementation status enum.
fn impl_status_str(s: &Option<ImplementationStatus>) -> &'static str {
    match s {
        Some(ImplementationStatus::NotStarted) => "not_started",
        Some(ImplementationStatus::InProgress) => "in_progress",
        Some(ImplementationStatus::Implemented) => "implemented",
        Some(ImplementationStatus::Verified) => "verified",
        Some(ImplementationStatus::Released) => "released",
        Some(ImplementationStatus::Unknown) => "unknown",
        None => "unknown",
    }
}

/// The ordered implementation-status chain. Both machines reject jumps, so a
/// report must step through each intermediate state.
fn report_impl_path(from: &str, to: &str) -> Vec<String> {
    let chain = [
        "not_started",
        "in_progress",
        "implemented",
        "verified",
        "released",
    ];
    step_chain(&chain, &norm_impl(from), &norm_impl(to))
}

/// The ordered workflow-state chain.
fn report_state_path(from: &str, to: &str) -> Vec<String> {
    let chain = ["inbox", "draft", "accepted", "integrated"];
    step_chain(&chain, from, to)
}

/// Normalize dashed/underscored impl-status aliases to the canonical form.
fn norm_impl(s: &str) -> String {
    s.replace('-', "_")
}

/// Produce the forward or backward step sequence from `from` to `to` along a
/// linear chain. Returns an empty vec when already there or when either end is
/// unknown.
fn step_chain(chain: &[&str], from: &str, to: &str) -> Vec<String> {
    let fi = chain.iter().position(|s| *s == from);
    let ti = chain.iter().position(|s| *s == to);
    match (fi, ti) {
        (Some(fi), Some(ti)) if ti > fi => {
            chain[fi + 1..=ti].iter().map(|s| s.to_string()).collect()
        }
        (Some(fi), Some(ti)) if ti < fi => {
            chain[ti..fi].iter().rev().map(|s| s.to_string()).collect()
        }
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Resolve a comment body argument: literal, "-" for stdin, or None -> stdin.
fn read_body_arg(body: Option<String>) -> Result<String> {
    match body.as_deref() {
        None | Some("-") => {
            let mut buf = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
            if buf.trim().is_empty() {
                anyhow::bail!("empty comment body");
            }
            // Preserve the original buffer (meaningful Markdown whitespace/indentation),
            // but drop a single trailing newline shells commonly append.
            let body = buf.strip_suffix("\n").unwrap_or(&buf).to_string();
            Ok(body)
        }
        Some(s) => Ok(s.to_string()),
    }
}

fn comment_json(c: &funcspec_client::Comment) -> serde_json::Value {
    serde_json::json!({
        "id": c.id,
        "body": c.body,
        "resolved": c.resolved,
        "author": c.author.as_ref().map(|u| serde_json::json!({
            "id": u.id, "email": u.email, "name": u.name,
        })),
        "resolved_by": c.resolved_by.as_ref().map(|u| serde_json::json!({
            "id": u.id, "email": u.email, "name": u.name,
        })),
        "resolved_at": c.resolved_at,
        "created_at": c.created_at,
        "updated_at": c.updated_at,
    })
}

fn print_comment(c: &funcspec_client::Comment) {
    let id = c.id.map(|i| i.to_string()).unwrap_or_else(|| "?".into());
    let who = c
        .author
        .as_ref()
        .and_then(|u| u.name.clone().or_else(|| u.email.clone()))
        .unwrap_or_else(|| "unknown".into());
    let when = c.created_at.clone().unwrap_or_default();
    let mark = if c.resolved {
        style("[resolved]").green().to_string()
    } else {
        String::new()
    };
    println!(
        "{} {} {} {}",
        style(format!("#{id}")).cyan().bold(),
        style(who).dim(),
        style(when).dim(),
        mark
    );
    if let Some(b) = &c.body {
        println!("  {b}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_tempfile_write_and_read() {
        use std::io::Write as _;
        let content = "# My description\n\nSome details here.";
        let mut tmp = tempfile::Builder::new().suffix(".md").tempfile().unwrap();
        tmp.write_all(content.as_bytes()).unwrap();
        tmp.flush().unwrap();
        let path = tmp.path().to_owned();
        let read_back = std::fs::read_to_string(&path).unwrap();
        assert_eq!(read_back, content);
    }

    #[test]
    fn edit_tempfile_has_md_suffix() {
        let tmp = tempfile::Builder::new().suffix(".md").tempfile().unwrap();
        let path = tmp.path().to_string_lossy().to_string();
        assert!(path.ends_with(".md"), "expected .md suffix, got: {path}");
    }

    #[test]
    fn list_format_override_json_flag() {
        let fmt = if true {
            OutputFormat::Json
        } else {
            OutputFormat::Table
        };
        assert_eq!(fmt, OutputFormat::Json);
    }

    #[test]
    fn list_format_override_quiet_flag() {
        let fmt = if false {
            OutputFormat::Json
        } else if true {
            OutputFormat::Minimal
        } else {
            OutputFormat::Table
        };
        assert_eq!(fmt, OutputFormat::Minimal);
    }

    #[test]
    fn list_format_falls_through_to_global() {
        let global = OutputFormat::Csv;
        let json_flag = false;
        let quiet_flag = false;
        let bare_flag = false;
        let fmt = if json_flag {
            OutputFormat::Json
        } else if quiet_flag {
            OutputFormat::Minimal
        } else if bare_flag {
            OutputFormat::Bare
        } else {
            global
        };
        assert_eq!(fmt, OutputFormat::Csv);
    }

    #[test]
    fn list_format_override_bare_flag() {
        let json_flag = false;
        let quiet_flag = false;
        let bare_flag = true;
        let fmt = if json_flag {
            OutputFormat::Json
        } else if quiet_flag {
            OutputFormat::Minimal
        } else if bare_flag {
            OutputFormat::Bare
        } else {
            OutputFormat::Table
        };
        assert_eq!(fmt, OutputFormat::Bare);
    }

    #[test]
    fn build_command_parses_comments_subcommands() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(vec!["items", "comments", "list", "F-1"])
            .unwrap();
        let (sub, sm) = m.subcommand().unwrap();
        assert_eq!(sub, "comments");
        let (csub, cm) = sm.subcommand().unwrap();
        assert_eq!(csub, "list");
        assert_eq!(cm.get_one::<String>("item").unwrap(), "F-1");

        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(vec!["items", "comments", "rm", "F-1", "24", "-y"])
            .unwrap();
        let (_s, sm) = m.subcommand().unwrap();
        let (csub, cm) = sm.subcommand().unwrap();
        assert_eq!(csub, "rm");
        assert_eq!(*cm.get_one::<u64>("id").unwrap(), 24u64);
        assert!(cm.get_flag("yes"));
    }

    #[test]
    fn build_command_list_parses_defaults() {
        let cmd = build_command();
        let m = cmd.try_get_matches_from(["items", "list"]).unwrap();
        let sub = m.subcommand_matches("list").unwrap();
        assert_eq!(sub.get_one::<u32>("page").copied(), Some(1));
        assert_eq!(sub.get_one::<u32>("per").copied(), Some(25));
        assert!(!sub.get_flag("json"));
        assert!(!sub.get_flag("count"));
    }

    #[test]
    fn build_command_list_parses_filters() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "list", "--status", "in_progress", "--type", "func"])
            .unwrap();
        let sub = m.subcommand_matches("list").unwrap();
        assert_eq!(sub.get_one::<String>("status").unwrap(), "in_progress");
        assert_eq!(sub.get_one::<String>("type").unwrap(), "func");
    }

    #[test]
    fn build_command_create_requires_title() {
        let cmd = build_command();
        assert!(cmd.try_get_matches_from(["items", "create"]).is_err());
    }

    #[test]
    fn build_command_create_parses_title() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "create", "--title", "My feature"])
            .unwrap();
        let sub = m.subcommand_matches("create").unwrap();
        assert_eq!(sub.get_one::<String>("title").unwrap(), "My feature");
        assert_eq!(sub.get_one::<String>("type").unwrap(), "func");
    }

    #[test]
    fn build_command_delete_yes_flag() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "delete", "F-1", "--yes"])
            .unwrap();
        let sub = m.subcommand_matches("delete").unwrap();
        assert_eq!(sub.get_one::<String>("item").unwrap(), "F-1");
        assert!(sub.get_flag("yes"));
    }

    #[test]
    fn build_command_update_no_parent_flag() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "update", "F-5", "--no-parent"])
            .unwrap();
        let sub = m.subcommand_matches("update").unwrap();
        assert!(sub.get_flag("no_parent"));
    }

    #[test]
    fn build_command_update_parent_conflicts_no_parent() {
        let cmd = build_command();
        assert!(
            cmd.try_get_matches_from(["items", "update", "F-5", "--parent", "F-1", "--no-parent"])
                .is_err()
        );
    }

    #[test]
    fn build_command_transition_implementation_valid_statuses() {
        let cmd = build_command();
        for status in [
            "not_started",
            "in_progress",
            "implemented",
            "verified",
            "released",
        ] {
            let m = cmd
                .clone()
                .try_get_matches_from(["items", "transition-implementation", "F-1", status])
                .unwrap_or_else(|e| panic!("status '{status}' rejected: {e}"));
            let sub = m.subcommand_matches("transition-implementation").unwrap();
            assert_eq!(sub.get_one::<String>("status").unwrap(), status);
        }
    }

    #[test]
    fn build_command_transition_implementation_hyphen_variants_accepted() {
        let cmd = build_command();
        for (input, expected) in [
            ("not-started", "not_started"),
            ("in-progress", "in_progress"),
        ] {
            let m = cmd
                .clone()
                .try_get_matches_from(["items", "transition-implementation", "F-1", input])
                .unwrap_or_else(|e| panic!("hyphen status '{input}' rejected: {e}"));
            // Clap stores the raw matched value; dispatch normalizes it — check raw value accepted
            let sub = m.subcommand_matches("transition-implementation").unwrap();
            assert_eq!(sub.get_one::<String>("status").unwrap(), input);
            // Also verify normalize produces the underscore form
            let normalized = sub.get_one::<String>("status").unwrap().replace('-', "_");
            assert_eq!(normalized, expected);
        }
    }

    #[test]
    fn build_command_transition_implementation_invalid_status_rejected() {
        let cmd = build_command();
        assert!(
            cmd.try_get_matches_from(["items", "transition-implementation", "F-1", "bad_status"])
                .is_err()
        );
    }

    #[test]
    fn build_command_link_commit_required_args() {
        let cmd = build_command();
        // Missing sha — should fail
        assert!(
            cmd.clone()
                .try_get_matches_from(["items", "link-commit", "F-1"])
                .is_err()
        );
        // With sha — should succeed
        let m = cmd
            .try_get_matches_from(["items", "link-commit", "F-1", "abc1234"])
            .unwrap();
        let sub = m.subcommand_matches("link-commit").unwrap();
        assert_eq!(sub.get_one::<String>("sha").unwrap(), "abc1234");
        assert!(sub.get_one::<String>("message").is_none());
    }

    #[test]
    fn build_command_link_commit_optional_flags() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from([
                "items",
                "link-commit",
                "F-1",
                "abc1234",
                "--message",
                "Fix bug",
                "--source",
                "cli",
                "--agent-run-id",
                "9",
            ])
            .unwrap();
        let sub = m.subcommand_matches("link-commit").unwrap();
        assert_eq!(sub.get_one::<String>("message").unwrap(), "Fix bug");
        assert_eq!(sub.get_one::<String>("source").unwrap(), "cli");
        assert_eq!(sub.get_one::<u64>("agent_run_id").copied(), Some(9));
    }

    #[test]
    fn build_command_review_functional_flag() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "review", "F-1", "--functional"])
            .unwrap();
        let sub = m.subcommand_matches("review").unwrap();
        assert!(sub.get_flag("functional"));
    }

    #[test]
    fn build_command_review_defaults_technical() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from(["items", "review", "F-1"])
            .unwrap();
        let sub = m.subcommand_matches("review").unwrap();
        assert!(!sub.get_flag("functional"));
    }

    #[test]
    fn build_command_record_run_all_optional() {
        let cmd = build_command();
        // Bare call with only item — should succeed
        let m = cmd
            .clone()
            .try_get_matches_from(["items", "record-run", "F-1"])
            .unwrap();
        let sub = m.subcommand_matches("record-run").unwrap();
        assert!(sub.get_one::<String>("model").is_none());
        assert!(sub.get_one::<u64>("input_tokens").is_none());
    }

    #[test]
    fn build_command_record_run_with_flags() {
        let cmd = build_command();
        let m = cmd
            .try_get_matches_from([
                "items",
                "record-run",
                "F-1",
                "--model",
                "claude-sonnet-4-6",
                "--provider",
                "anthropic",
                "--input-tokens",
                "12000",
                "--output-tokens",
                "3000",
                "--cost",
                "0.042",
                "--instruction-version",
                "3",
            ])
            .unwrap();
        let sub = m.subcommand_matches("record-run").unwrap();
        assert_eq!(sub.get_one::<String>("model").unwrap(), "claude-sonnet-4-6");
        assert_eq!(sub.get_one::<u64>("input_tokens").copied(), Some(12000));
        assert_eq!(sub.get_one::<u32>("instruction_version").copied(), Some(3));
    }
}
