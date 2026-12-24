//! Helpers for tests that run the real program and real Git.

// Each test file uses only some of these.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A new folder that Git does not treat as part of this repository.
pub fn empty_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("old test folder should be removable");
    }
    fs::create_dir_all(&folder).expect("test folder should be created");
    folder
}

pub fn empty_repo(name: &str) -> PathBuf {
    let repo = empty_folder(name);
    git(&repo, &["init", "--quiet"]);
    repo
}

/// Runs a program without the Git settings of the person running the tests.
fn isolated(program: &str, folder: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let temp = env!("CARGO_TARGET_TMPDIR");
    Command::new(program)
        .args(args)
        .current_dir(folder)
        .env("GIT_CEILING_DIRECTORIES", temp)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", Path::new(temp).join("no-such-config"))
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .env_remove("COMMIT_ROAST_SPICE")
        .envs(env.iter().copied())
        .output()
        .expect("program should start")
}

pub fn commit_roast(folder: &Path, args: &[&str]) -> Output {
    commit_roast_with_env(folder, args, &[])
}

pub fn commit_roast_with_env(folder: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    isolated(env!("CARGO_BIN_EXE_commit-roast"), folder, args, env)
}

pub fn stdout(folder: &Path, args: &[&str]) -> String {
    let output = commit_roast(folder, args);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("output should be UTF-8")
}

/// Runs the program, checks that it fails, and returns the error text.
pub fn error(folder: &Path, args: &[&str]) -> String {
    let output = commit_roast(folder, args);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    String::from_utf8(output.stderr).expect("errors should be UTF-8")
}

/// Runs Git, checks that it works, and returns everything it printed.
pub fn git(folder: &Path, args: &[&str]) -> String {
    git_with_env(folder, args, &[])
}

pub fn git_with_env(folder: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let output = isolated("git", folder, args, env);
    assert!(output.status.success(), "{output:?}");
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    text
}

pub fn write(folder: &Path, path: &str, content: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().expect("path should have a parent")).unwrap();
    fs::write(path, content).unwrap();
}
