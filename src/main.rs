mod git;
mod hook;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::builder::PossibleValuesParser;
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use commit_roast::{
    Change, ChangeKind, Hints, Part, Secret, Spice, TYPES, check, find_secrets, generate,
    is_generated, roast, score, split, subject, suggest, without_comments,
};
use serde::Serialize;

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

    /// Print JSON for other programs
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Roast the last commit
    Last,
    /// Print a message for the staged files
    Generate {
        /// The type of the change [default: guessed]
        #[arg(long = "type", value_name = "TYPE", value_parser = PossibleValuesParser::new(TYPES))]
        kind: Option<String>,

        /// Why you made the change, added below the first line
        #[arg(
            long,
            value_name = "REASON",
            default_value = "",
            hide_default_value = true
        )]
        why: String,
    },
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
        None => roast_message(
            &cli.message.unwrap_or_default(),
            level(cli.spice)?,
            cli.json,
        ),
        Some(Action::Last) => roast_last_commit(level(cli.spice)?, cli.json),
        Some(Action::Generate { kind, why }) => generate_message(kind.as_deref(), &why, cli.json),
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

/// What the program says about one message.
#[derive(Serialize)]
struct Verdict {
    #[serde(skip)]
    subject: String,
    /// Missing if Git wrote the message.
    score: Option<u8>,
    roast: String,
    problems: Vec<&'static str>,
    suggestion: Option<String>,
}

impl Verdict {
    fn new(message: &str, changes: &[Change], spice: Spice) -> Self {
        if is_generated(message) {
            return Self {
                subject: printable(subject(message)),
                score: None,
                roast: "Git wrote this message, so there is nothing to roast.".to_string(),
                problems: Vec::new(),
                suggestion: None,
            };
        }

        let problems = check(message);
        Self {
            subject: printable(subject(message)),
            score: Some(score(&problems)),
            roast: roast(&problems, spice, seed_from_clock()).to_string(),
            problems: problems.iter().map(|problem| problem.advice()).collect(),
            suggestion: suggest(message, changes).map(|text| printable(&text)),
        }
    }

    fn to_text(&self) -> String {
        let Some(score) = self.score else {
            return self.roast.clone();
        };
        let mut text = format!("Score: {score}/10\n\"{}\". {}", self.subject, self.roast);
        for problem in &self.problems {
            text.push_str(&format!("\n- {problem}"));
        }
        if let Some(suggestion) = &self.suggestion {
            text.push_str(&format!("\nTry: {suggestion}"));
        }
        text
    }
}

#[derive(Serialize)]
struct Generated {
    message: Option<String>,
    files: Vec<ChangedFile>,
    secrets: Vec<FoundSecret>,
    /// Empty if one commit is fine.
    parts: Vec<CommitPart>,
}

#[derive(Serialize)]
struct CommitPart {
    message: String,
    files: Vec<String>,
    /// The files, and where moved files were before.
    paths: Vec<String>,
}

#[derive(Serialize)]
struct FoundSecret {
    path: String,
    /// Missing if the whole file is the problem.
    line: Option<usize>,
    kind: &'static str,
}

#[derive(Serialize)]
struct ChangedFile {
    path: String,
    change: &'static str,
}

fn roast_message(message: &str, spice: Spice, json: bool) -> Result<String, String> {
    // Roasting works anywhere, so a missing repository is not an error here.
    let changes = git::staged_changes().unwrap_or_default();
    let verdict = Verdict::new(message, &changes, spice);
    if json {
        return to_json(&verdict);
    }

    let mut text = verdict.to_text();
    let needs_files = !verdict.problems.is_empty() && verdict.suggestion.is_none();
    if needs_files && changes.is_empty() {
        text.push_str("\nTip: stage your files with git add to get a suggestion");
    }
    Ok(text)
}

fn roast_last_commit(spice: Spice, json: bool) -> Result<String, String> {
    let commit = git::last_commit()?;
    let verdict = Verdict::new(&commit.message, &commit.changes, spice);
    if json {
        to_json(&verdict)
    } else {
        Ok(verdict.to_text())
    }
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

    let changes = git::staged_changes().unwrap_or_default();
    let verdict = Verdict::new(&message, &changes, spice);
    let mut text = verdict.to_text();
    if verdict.suggestion.is_some() {
        text.push_str("\nChange it with: git commit --amend");
    }
    let secrets = find_secrets(&changes);
    if !secrets.is_empty() {
        text.push_str(&format!(
            "\n{}\nUndo the commit before you push: git reset --soft HEAD~1",
            describe_secrets(&secrets)
        ));
    }
    Ok(text)
}

fn generate_message(kind: Option<&str>, reason: &str, json: bool) -> Result<String, String> {
    // Git can be slow to start, so this does not wait for one after the other.
    let branch = thread::spawn(git::current_branch);
    let changes = git::staged_changes()?;
    let branch = branch.join().unwrap_or_default();
    let hints = Hints {
        kind,
        reason,
        branch: &branch,
    };
    let secrets = find_secrets(&changes);
    let parts = split(&changes, &hints);
    let message = generate(&changes, &hints).map(|text| printable_lines(&text));
    if json {
        let files = changes
            .into_iter()
            .map(|change| ChangedFile {
                path: change.path,
                change: match change.kind {
                    ChangeKind::Added => "added",
                    ChangeKind::Modified => "modified",
                    ChangeKind::Deleted => "deleted",
                    ChangeKind::Renamed => "renamed",
                },
            })
            .collect();
        let secrets = secrets
            .into_iter()
            .map(|Secret { path, line, kind }| FoundSecret { path, line, kind })
            .collect();
        return to_json(&Generated {
            message,
            files,
            secrets,
            parts: parts
                .into_iter()
                .map(|part| CommitPart {
                    message: printable_lines(&part.message),
                    files: part.files,
                    paths: part.paths,
                })
                .collect(),
        });
    }

    if changes.is_empty() {
        return Err("no files are staged. Choose them with git add first".to_string());
    }
    if !secrets.is_empty() {
        // Kept apart from the message, which other programs may read.
        eprintln!("{}", describe_secrets(&secrets));
    }
    if !parts.is_empty() {
        eprintln!("{}", describe_parts(&parts));
    }
    message.ok_or("could not find a good message for these files".to_string())
}

/// Says where the secrets are, but never shows them.
fn describe_secrets(secrets: &[Secret]) -> String {
    let mut text = "Warning: these staged files may hold secrets:".to_string();
    for Secret { path, line, kind } in secrets {
        let path = printable(path);
        match line {
            Some(line) => text.push_str(&format!("\n- {path}:{line}: {kind}")),
            None => text.push_str(&format!("\n- {path}: {kind}")),
        }
    }
    text
}

fn describe_parts(parts: &[Part]) -> String {
    let mut text = format!("Tip: this looks like {} commits:", parts.len());
    for part in parts {
        text.push_str(&format!(
            "\n- {} ({})",
            printable(subject(&part.message)),
            printable(&part.files.join(", "))
        ));
    }
    text
}

fn to_json(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| format!("could not write JSON: {error}"))
}

/// Control characters could change the terminal, so they are not printed.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

fn printable_lines(text: &str) -> String {
    text.lines().map(printable).collect::<Vec<_>>().join("\n")
}

/// Changes on every run, so the same message gets different roasts.
fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        // Windows clocks tick in steps of 100 nanoseconds.
        .map_or(0, |time| (time.as_nanos() / 100) as u64)
}
