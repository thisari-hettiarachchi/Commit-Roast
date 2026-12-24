mod common;

use std::path::Path;
use std::process::Output;

use commit_roast::{Spice, check, roast};
use common::{commit_roast_with_env, empty_folder, empty_repo, git, stdout, write};

const ENV: &str = "COMMIT_ROAST_SPICE";

/// Checks that the output has a line of this level, and so of no other level.
#[track_caller]
fn assert_spice(text: &str, message: &str, spice: Spice) {
    let problems = check(message);
    let found = (0..100).any(|seed| text.contains(roast(&problems, spice, seed)));
    assert!(found, "expected {spice:?}: {text}");
}

fn text(output: &Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn run_with_env(folder: &Path, args: &[&str], value: &str) -> Output {
    commit_roast_with_env(folder, args, &[(ENV, value)])
}

#[test]
fn uses_medium_unless_told_otherwise() {
    let folder = empty_folder("spice");

    assert_spice(&stdout(&folder, &["wip"]), "wip", Spice::Medium);
    assert_spice(
        &stdout(&folder, &["wip", "--spice", "mild"]),
        "wip",
        Spice::Mild,
    );
    assert_spice(
        &stdout(&folder, &["--spice", "savage", "wip"]),
        "wip",
        Spice::Savage,
    );
}

#[test]
fn the_environment_variable_sets_the_default() {
    let folder = empty_folder("spice-env");

    let from_env = run_with_env(&folder, &["wip"], "Savage");
    assert_spice(&text(&from_env), "wip", Spice::Savage);
    let flag_wins = run_with_env(&folder, &["wip", "--spice", "mild"], "savage");
    assert_spice(&text(&flag_wins), "wip", Spice::Mild);
    let empty = run_with_env(&folder, &["wip"], "");
    assert_spice(&text(&empty), "wip", Spice::Medium);
}

#[test]
fn rejects_unknown_levels() {
    let folder = empty_folder("spice-unknown");

    let from_env = run_with_env(&folder, &["wip"], "nuclear");
    assert_eq!(from_env.status.code(), Some(1));
    let error = String::from_utf8_lossy(&from_env.stderr).into_owned();
    assert!(
        error.contains(ENV) && error.contains("mild, medium"),
        "{error}"
    );
}

#[test]
fn works_before_and_after_a_command() {
    let repo = empty_repo("spice-last");
    git(&repo, &["commit", "--allow-empty", "-m", "wip"]);

    assert_spice(
        &stdout(&repo, &["last", "--spice", "mild"]),
        "wip",
        Spice::Mild,
    );
    assert_spice(
        &stdout(&repo, &["--spice", "savage", "last"]),
        "wip",
        Spice::Savage,
    );
}

#[test]
fn install_remembers_the_level() {
    let repo = empty_repo("spice-hook");
    write(&repo, "a.rs", "");

    stdout(&repo, &["install", "--spice", "savage"]);
    assert_spice(
        &git(&repo, &["commit", "--allow-empty", "-m", "wip"]),
        "wip",
        Spice::Savage,
    );

    // Installing again changes the level, and uninstall still knows the hook.
    stdout(&repo, &["install", "--spice", "mild"]);
    assert_spice(
        &git(&repo, &["commit", "--allow-empty", "-m", "wip"]),
        "wip",
        Spice::Mild,
    );
    stdout(&repo, &["uninstall"]);
}

#[test]
fn a_message_and_a_command_do_not_mix() {
    let output = commit_roast_with_env(&empty_folder("spice-mix"), &["wip", "last"], &[]);

    assert_eq!(output.status.code(), Some(2));
}
