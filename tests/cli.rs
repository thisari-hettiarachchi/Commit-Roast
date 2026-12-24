mod common;

use common::{commit_roast, empty_folder, empty_repo, git, stdout, write};

#[test]
fn roasts_a_bad_message() {
    let text = stdout(&empty_folder("bad"), &["fix stuff"]);

    assert!(text.starts_with("Score: 2/10\n\"fix stuff\". "), "{text}");
    assert!(text.contains("\n- Too vague"), "{text}");
    assert!(text.contains("\n- No type"), "{text}");
}

#[test]
fn praises_a_good_message() {
    let text = stdout(&empty_folder("good"), &["feat: add login page"]);

    assert!(text.starts_with("Score: 10/10\n"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn handles_an_empty_message() {
    let text = stdout(&empty_folder("empty"), &[""]);

    assert!(text.starts_with("Score: 0/10\n"), "{text}");
}

#[test]
fn does_not_roast_messages_that_git_wrote() {
    let text = stdout(&empty_folder("generated"), &["Merge branch 'main'"]);

    assert!(!text.contains("Score"), "{text}");
    assert!(text.contains("Git wrote"), "{text}");
}

#[test]
fn suggests_a_message_from_the_staged_files() {
    let repo = empty_repo("staged");
    write(&repo, "src/auth/login.rs", "");
    write(&repo, "not-staged.rs", "");
    git(&repo, &["add", "src"]);

    // Paths must not depend on the folder the command runs in.
    let text = stdout(&repo.join("src"), &["fix stuff"]);

    assert!(text.ends_with("\nTry: fix(auth): add login\n"), "{text}");
}

#[test]
fn asks_for_staged_files_when_it_needs_them() {
    let folder = empty_folder("no-repo");

    assert!(stdout(&folder, &["fix stuff"]).contains("\nTip: "));
    assert!(!stdout(&folder, &["add login page"]).contains("\nTip: "));
}

#[test]
fn does_not_print_control_characters_from_the_message() {
    let folder = empty_folder("control");

    assert!(!stdout(&folder, &["fix \u{1b}[31mstuff"]).contains('\u{1b}'));
    assert!(!stdout(&folder, &["add \u{1b}[31mlogin page"]).contains('\u{1b}'));
}

#[test]
fn prints_its_version() {
    let text = stdout(&empty_folder("version"), &["--version"]);

    assert_eq!(
        text.trim(),
        concat!("commit-roast ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn fails_without_a_message() {
    let output = commit_roast(&empty_folder("usage"), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage"));
}
