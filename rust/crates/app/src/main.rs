use clap::{Parser, Subcommand};
use easy_personal_core::store::{read_info, store_path};
use std::path::PathBuf;
use std::process::ExitCode;

mod agent_routes;
mod agent_run;
mod alerts;
mod answer_bridge;
mod api;
mod app_session;
mod app_session_routes;
mod brain_routes;
mod claude_cli;
mod cli_cmds;
mod connector_cmd;
mod connector_writes;
mod diff_routes;
#[cfg(any(feature = "window", test))]
mod display;
mod doctor_cmd;
mod families;
mod flows;
mod herdr;
mod herdr_send;
mod hooks_cmd;
mod ingest_cmd;
use easy_personal_keychain as keychain;
mod addon_routes;
mod jobs_routes;
mod legacy;
mod live_feed;
mod mcp;
mod mcp_http;
mod note_routes;
mod permission_suggestions;
mod sampler;
mod schedule_cmd;
mod server;
mod session_names;
mod session_procs;
mod static_files;
mod store_check_cmd;
mod sync_apply;
mod term_routes;
mod term_session;
mod transcript_route;
#[cfg(any(feature = "window", test))]
mod tray;
mod window;
mod writes;

#[derive(Parser)]
#[command(version, about = "Rust port of easy-personal")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the store's version and row counts (opens it read-only; never writes)
    StoreInfo {
        /// Print one JSON object instead of text
        #[arg(long)]
        json: bool,
    },
    /// Read-only health check of the store: file, version, integrity, row counts, sources, backups (never writes). Exit 0 healthy, 1 a problem, 3 not fully checked, 130 Ctrl-C
    StoreCheck {
        /// Print one JSON object instead of text
        #[arg(long)]
        json: bool,
        /// Run the full integrity check with no time limit (can take minutes)
        #[arg(long)]
        full: bool,
    },
    /// Copy new Claude Code transcript metadata into the store (events only; takes the ingest lock; never migrates)
    Ingest {
        /// Transcript root of the default account (default: its own `projects` folder)
        #[arg(long, value_name = "PATH")]
        source: Option<PathBuf>,
        /// Delete events older than N days (default: keep all)
        #[arg(long, value_name = "N", allow_negative_numbers = true, value_parser = clap::value_parser!(i64).range(1..))]
        retention_days: Option<i64>,
    },
    /// Run ingest daily on a systemd user timer (same unit names as `easy-personal schedule`)
    Schedule {
        #[command(subcommand)]
        action: schedule_cmd::Action,
    },
    /// Serve the dashboard API on 127.0.0.1 (a free port, a per-run token) until Ctrl-C; `dashboard` is Python's name for it. Not read-only for two features, both off until you choose an agent run account: the agent run routes (`/api/agent-run`) can start your own `claude` for the fixed `investigate` job, and the app session routes (`/api/app-sessions`) can start it as a session you talk to; Ctrl-C ends a run and the sessions that are going. The Brain page's switch (`/api/brain/state`) runs your own `easy-brain on` or `easy-brain off` on your confirmed click, and the top bar's Note button (`/api/note`) runs your own `easy-note add` with the text you save. The Jobs routes (`/api/jobs`) make, change, pause, run and delete only the scheduled jobs the app made, as systemd user timers, on your confirmed click; the Workspaces page's Add-ons (`/api/repos/addons`) run your own `claude mcp add-json` or `claude mcp remove` with `--scope project` in a workspace repo on your confirmed click
    #[command(alias = "dashboard")]
    Serve {
        /// Also serve the built dashboard's files from this folder, from the same origin (no token for the page)
        #[arg(long, value_name = "DIR")]
        static_dir: Option<PathBuf>,
        /// Do not ingest before the start (default: ingest first, as Python's `dashboard`)
        #[arg(long)]
        no_ingest: bool,
        /// Raise desktop alerts (a session waiting or failing, a plan limit, disk, RAM or battery) over the session D-Bus; they are listed at `GET /api/alerts`
        #[arg(long)]
        alerts: bool,
    },
    /// Machine status of this computer now: CPU, RAM, disk of the store's folder, load, battery, `claude` processes ("no data" where the OS gives none)
    Machine {
        /// Print one JSON object (the same keys as a sample of `GET /api/machine`) instead of text
        #[arg(long)]
        json: bool,
    },
    /// Print the shared core status (the MCP `ping` text)
    Ping,
    /// Sessions per week (Monday, UTC) and how many used an easy-personal MCP tool (opens the store read-only)
    Adoption {
        /// How many weeks, newest first, this week included
        #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..=520))]
        weeks: u32,
        /// Print one JSON object instead of text
        #[arg(long)]
        json: bool,
    },
    /// Usage summary for a period, or its breakdown with `--by` (same JSON as the MCP `usage_summary` / `usage_breakdown`)
    Usage(cli_cmds::UsageArgs),
    /// Long or tool-heavy sessions (same JSON as the MCP `session_outliers`)
    Outliers(cli_cmds::OutliersArgs),
    /// Declared usage rules that fired (same JSON as the MCP `warnings`)
    Warnings(cli_cmds::ScopeArgs),
    /// Improvement plan by priority (same JSON as the MCP `improvement_plan`)
    Plan(cli_cmds::ScopeArgs),
    /// What the Easy Kit did per project (same JSON as the MCP `kit_summary`)
    Kit(cli_cmds::ScopeArgs),
    /// Kit servers linked to cheaper or better sessions (same as the MCP `kit_findings`)
    KitFindings(cli_cmds::KitFindingsArgs),
    /// Tokens per good result and per task done, per task branch (same JSON as the MCP `effectiveness`)
    Effectiveness(cli_cmds::EffectivenessArgs),
    /// List, create, edit or delete workspaces (store only: a change that needs the `claude` CLI is refused until T050)
    Workspace {
        #[command(subcommand)]
        action: cli_cmds::WorkspaceAction,
    },
    /// Agent accounts under the agent root (`EASY_PERSONAL_AGENT_ROOT`, else `HOME`): list, confirm, ignore, add, use
    Account {
        #[command(subcommand)]
        action: cli_cmds::AccountAction,
    },
    /// Add, remove, move, rename and sync provider connectors (secrets in the keychain; Claude Code entries through `claude`)
    Connector {
        #[command(subcommand)]
        action: connector_cmd::ConnectorAction,
    },
    /// Check the keychain, the `claude` CLI, the launcher and each connector entry (reads only; exit 1 on a FAIL line)
    Doctor,
    /// Serve the MCP tools over stdio (JSON-RPC on stdout, nothing else) or over loopback HTTP (`--transport http`)
    Mcp(mcp::Args),
    /// Agent run: turn on or off, show the state, or run the fixed `investigate` job now with your own Claude Code (off by default)
    AgentRun {
        #[command(subcommand)]
        action: agent_run::Action,
    },
    /// Answer terminal sessions from the app: add or remove the two Claude Code hook entries of an account (off by default; add-only)
    Hooks {
        #[command(subcommand)]
        action: hooks_cmd::Action,
    },
    /// The hook command Claude Code runs for those entries (not for typing by hand)
    Hook {
        #[command(subcommand)]
        action: answer_bridge::HookAction,
    },
    /// Open the dashboard in a window (needs a build with `--features window` and a display)
    App {
        /// Serve the built dashboard's files from this folder, from the same origin as the API
        #[arg(long, value_name = "DIR")]
        static_dir: PathBuf,
        /// Exit 0 with `self-test: ok` once the page made one authenticated API request, exit 3 after 20 s without
        #[arg(long, hide = true)]
        self_test: bool,
        /// Do not ingest before the start (default: ingest first)
        #[arg(long)]
        no_ingest: bool,
        /// Raise desktop alerts (a session waiting or failing, a plan limit, disk, RAM or battery) over the session D-Bus; they are listed at `GET /api/alerts`
        #[arg(long)]
        alerts: bool,
        /// Open this process's own window and start no tray (by default `app` starts the tray, which owns the one dashboard window, and exits)
        #[arg(long)]
        no_tray: bool,
    },
    /// Show a tray icon with the live state and raise desktop alerts, in one process per user (needs a build with `--features window`)
    Tray {
        /// Serve the built dashboard's files from this folder ("Open dashboard" shows it)
        #[arg(long, value_name = "DIR")]
        static_dir: Option<PathBuf>,
        /// Write (on) or remove (off) the login entry `$XDG_CONFIG_HOME/autostart/easy-personal-tray.desktop`, then exit
        #[arg(long, value_parser = ["on", "off"])]
        autostart: Option<String>,
        /// Show the dashboard window: open it at start, or when a tray already runs ask that tray to show its window and exit
        #[arg(long)]
        show: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::StoreInfo { json } => match store_path().and_then(|path| read_info(&path)) {
            Ok(info) => {
                if json {
                    println!("{}", info.json());
                } else {
                    print!("{}", info.text());
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("easy-personal-rs: {e}");
                ExitCode::from(e.exit_code() as u8)
            }
        },
        Command::StoreCheck { json, full } => store_check_cmd::run(json, full),
        Command::Ingest {
            source,
            retention_days,
        } => ingest_cmd::run(source, retention_days),
        Command::Schedule { action } => schedule_cmd::run(action),
        Command::Serve {
            static_dir,
            no_ingest,
            alerts,
        } => {
            if !no_ingest {
                ingest_cmd::startup(); // before the live feed's thread starts (it starts inside `server::run`)
            }
            match server::run(static_dir.as_deref(), alerts) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("easy-personal-rs: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::App {
            static_dir,
            self_test,
            no_ingest,
            alerts,
            no_tray,
        } => {
            if !no_ingest && cfg!(feature = "window") {
                ingest_cmd::startup(); // a build with no window starts nothing, so it ingests nothing
            }
            window::run(&static_dir, self_test, alerts, no_tray)
        }
        Command::Tray {
            static_dir,
            autostart,
            show,
        } => window::tray(static_dir.as_deref(), autostart.as_deref(), show),
        Command::Mcp(args) => mcp::main(args),
        Command::Machine { json } => cli_cmds::machine(json),
        Command::Ping => cli_cmds::ping(),
        Command::Adoption { weeks, json } => cli_cmds::adoption(weeks, json),
        Command::Usage(args) => cli_cmds::usage(args),
        Command::Outliers(args) => cli_cmds::outliers(args),
        Command::Warnings(args) => cli_cmds::warnings(args),
        Command::Plan(args) => cli_cmds::plan(args),
        Command::Kit(args) => cli_cmds::kit(args),
        Command::KitFindings(args) => cli_cmds::kit_findings(args),
        Command::Effectiveness(args) => cli_cmds::effectiveness(args),
        Command::Workspace { action } => cli_cmds::workspace(action),
        Command::Account { action } => cli_cmds::account(action),
        Command::Connector { action } => connector_cmd::run(action),
        Command::Doctor => doctor_cmd::run(),
        Command::AgentRun { action } => agent_run::main(action),
        Command::Hooks { action } => hooks_cmd::run(action),
        Command::Hook { action } => answer_bridge::ask_main(&action),
    }
}
