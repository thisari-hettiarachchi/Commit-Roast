use clap::Parser;

/// Roasts your bad Git commit messages, then suggests a better one.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// The commit message to roast
    message: String,
}

fn main() {
    let cli = Cli::parse();
    println!("\"{}\"", cli.message);
    println!("Commit Roast is warming up. Roasts are coming soon.");
}
