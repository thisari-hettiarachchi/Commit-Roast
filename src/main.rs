use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;
use commit_roast::{check, roast, score, subject};

/// Roasts your bad Git commit messages, then suggests a better one.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// The commit message to roast
    message: String,
}

fn main() {
    let cli = Cli::parse();
    println!("{}", report(&cli.message, seed_from_clock()));
}

fn report(message: &str, seed: u64) -> String {
    let problems = check(message);
    // Control characters could change the terminal, so they are not printed.
    let subject: String = subject(message)
        .chars()
        .filter(|c| !c.is_control())
        .collect();

    let mut report = format!(
        "Score: {}/10\n\"{subject}\". {}",
        score(&problems),
        roast(&problems, seed),
    );
    for problem in problems {
        report.push_str("\n- ");
        report.push_str(problem.advice());
    }
    report
}

/// Changes on every run, so the same message gets different roasts.
fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        // Windows clocks tick in steps of 100 nanoseconds.
        .map_or(0, |time| (time.as_nanos() / 100) as u64)
}
