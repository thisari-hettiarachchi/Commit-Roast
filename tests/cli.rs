use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A new folder that Git does not treat as part of this repository.
fn empty_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("old test folder should be removable");
    }
    fs::create_dir_all(&folder).expect("test folder should be created");
    folder
}

fn isolated(program: &str, folder: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .current_dir(folder)
        .env("GIT_CEILING_DIRECTORIES", env!("CARGO_TARGET_TMPDIR"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE");
    command
}

fn commit_roast_in(folder: &Path, args: &[&str]) -> Output {
    isolated(env!("CARGO_BIN_EXE_commit-roast"), folder)
        .args(args)
        .output()
        .expect("commit-roast should start")
}

fn stdout_in(folder: &Path, args: &[&str]) -> String {
    let output = commit_roast_in(folder, args);
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("output should be UTF-8")
}

fn git(folder: &Path, args: &[&str]) {
    let output = isolated("git", folder)
        .args(args)
        .output()
        .expect("git should start");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn roasts_a_bad_message() {
    let text = stdout_in(&empty_folder("bad"), &["fix stuff"]);

    assert!(text.starts_with("Score: 2/10\n\"fix stuff\". "), "{text}");
    assert!(text.contains("\n- Too vague"), "{text}");
    assert!(text.contains("\n- No type"), "{text}");
}

#[test]
fn praises_a_good_message() {
    let text = stdout_in(&empty_folder("good"), &["feat: add login page"]);

    assert!(text.starts_with("Score: 10/10\n"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn handles_an_empty_message() {
    let text = stdout_in(&empty_folder("empty"), &[""]);

    assert!(text.starts_with("Score: 0/10\n"), "{text}");
}

#[test]
fn suggests_a_message_from_the_staged_files() {
    let repo = empty_folder("staged");
    git(&repo, &["init", "--quiet"]);
    fs::create_dir_all(repo.join("src/auth")).unwrap();
    fs::write(repo.join("src/auth/login.rs"), "").unwrap();
    fs::write(repo.join("not-staged.rs"), "").unwrap();
    git(&repo, &["add", "src"]);

    // Paths must not depend on the folder the command runs in.
    let text = stdout_in(&repo.join("src"), &["fix stuff"]);

    assert!(text.ends_with("\nTry: fix(auth): add login\n"), "{text}");
}

#[test]
fn asks_for_staged_files_when_it_needs_them() {
    let folder = empty_folder("no-repo");

    assert!(stdout_in(&folder, &["fix stuff"]).contains("\nTip: "));
    assert!(!stdout_in(&folder, &["add login page"]).contains("\nTip: "));
}

#[test]
fn does_not_print_control_characters_from_the_message() {
    let folder = empty_folder("control");

    assert!(!stdout_in(&folder, &["fix \u{1b}[31mstuff"]).contains('\u{1b}'));
    assert!(!stdout_in(&folder, &["add \u{1b}[31mlogin page"]).contains('\u{1b}'));
}

#[test]
fn prints_its_version() {
    let text = stdout_in(&empty_folder("version"), &["--version"]);

    assert_eq!(
        text.trim(),
        concat!("commit-roast ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn fails_without_a_message() {
    let output = commit_roast_in(&empty_folder("usage"), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage"));
}
