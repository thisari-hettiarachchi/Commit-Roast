mod git;
mod hook;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use commit_roast::{
    Change, Spice, check, is_generated, roast, score, subject, suggest, without_comments,
};

const SPICE_VARIABLE: &str = "COMMIT_ROAST_SPICE";

/// Roasts your bad Git commit messages, then suggests a better one.
#[derive(Parser)]
#[command(version, about, subcommand_negates_reqs = true)]
struct Cli {
    /// The commit message to roast
    #[arg(required = true)]
    message: Option<String>,

    /// How harsh the roasts are [default: COMMIT_ROAST_SPICE or medium]
    #[arg(long, global = true, value_name = "LEVEL", ignore_case = true)]
    spice: Option<Spice>,

    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Roast the last commit
    Last,
    /// Roast every new commit in this repository
    Install,
    /// Stop roasting new commits in this repository
    Uninstall,
    /// Called by the Git hook with the path of the message file
    #[command(hide = true)]
    Hook { file: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.message.is_some() && cli.command.is_some() {
        Cli::command()
            .error(
                ErrorKind::ArgumentConflict,
                "give a message or a command, not both",
            )
            .exit();
    }

    match run(cli) {
        Ok(text) if text.is_empty() => ExitCode::SUCCESS,
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("commit-roast: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<String, String> {
    match cli.command {
        None => Ok(roast_message(
            &cli.message.unwrap_or_default(),
            level(cli.spice)?,
        )),
        Some(Action::Last) => roast_last_commit(level(cli.spice)?),
        Some(Action::Hook { file }) => roast_message_file(&file, level(cli.spice)?),
        Some(Action::Install) => hook::install(cli.spice).map(|path| {
            format!(
                "Installed {}. New commits will be roasted, never blocked.",
                path.display()
            )
        }),
        Some(Action::Uninstall) => {
            hook::uninstall().map(|path| format!("Removed {}.", path.display()))
        }
    }
}

/// Uses the option, then the environment variable, then the default.
fn level(option: Option<Spice>) -> Result<Spice, String> {
    if let Some(spice) = option {
        return Ok(spice);
    }
    match std::env::var_os(SPICE_VARIABLE) {
        Some(value) if !value.is_empty() => Spice::from_str(&value.to_string_lossy(), true)
            .map_err(|_| format!("{SPICE_VARIABLE} must be mild, medium or savage")),
        _ => Ok(Spice::default()),
    }
}

fn roast_message(message: &str, spice: Spice) -> String {
    if is_generated(message) {
        return "Git wrote this message, so there is nothing to roast.".to_string();
    }
    let changes = git::staged_changes();
    let mut report = report(message, &changes, spice);
    if changes.is_empty() && !check(message).is_empty() && suggest(message, &changes).is_none() {
        report.push_str("\nTip: stage your files with git add to get a suggestion");
    }
    report
}

fn roast_last_commit(spice: Spice) -> Result<String, String> {
    let commit = git::last_commit()?;
    if is_generated(&commit.message) {
        return Ok("Git wrote the last message, so there is nothing to roast.".to_string());
    }
    Ok(report(&commit.message, &commit.changes, spice))
}

/// Returns nothing if there is nothing to say about the commit.
fn roast_message_file(file: &Path, spice: Spice) -> Result<String, String> {
    let bytes =
        fs::read(file).map_err(|error| format!("could not read {}: {error}", file.display()))?;
    let message = without_comments(&String::from_utf8_lossy(&bytes));

    // Git stops by itself if the message is empty.
    if subject(&message).is_empty() || is_generated(&message) {
        return Ok(String::new());
    }

    let changes = git::staged_changes();
    let mut report = report(&message, &changes, spice);
    if suggest(&message, &changes).is_some() {
        report.push_str("\nChange it with: git commit --amend");
    }
    Ok(report)
}

fn report(message: &str, changes: &[Change], spice: Spice) -> String {
    let problems = check(message);
    let mut lines = vec![
        format!("Score: {}/10", score(&problems)),
        format!(
            "\"{}\". {}",
            subject(message),
            roast(&problems, spice, seed_from_clock())
        ),
    ];
    lines.extend(
        problems
            .iter()
            .map(|problem| format!("- {}", problem.advice())),
    );
    lines.extend(suggest(message, changes).map(|suggestion| format!("Try: {suggestion}")));

    // Control characters could change the terminal, so they are not printed.
    for line in &mut lines {
        line.retain(|c| !c.is_control());
    }
    lines.join("\n")
}

/// Changes on every run, so the same message gets different roasts.
fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        // Windows clocks tick in steps of 100 nanoseconds.
        .map_or(0, |time| (time.as_nanos() / 100) as u64)
}
