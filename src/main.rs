mod git;

use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;
use commit_roast::{Change, check, roast, score, subject, suggest};

/// Roasts your bad Git commit messages, then suggests a better one.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// The commit message to roast
    message: String,
}

fn main() {
    let cli = Cli::parse();
    let report = report(&cli.message, &git::staged_changes(), seed_from_clock());
    println!("{report}");
}

fn report(message: &str, changes: &[Change], seed: u64) -> String {
    let problems = check(message);
    let mut lines = vec![
        format!("Score: {}/10", score(&problems)),
        format!("\"{}\". {}", subject(message), roast(&problems, seed)),
    ];
    lines.extend(
        problems
            .iter()
            .map(|problem| format!("- {}", problem.advice())),
    );

    if let Some(suggestion) = suggest(message, changes) {
        lines.push(format!("Try: {suggestion}"));
    } else if !problems.is_empty() && changes.is_empty() {
        lines.push("Tip: stage your files with git add to get a suggestion".to_string());
    }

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
