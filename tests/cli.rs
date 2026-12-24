use std::process::{Command, Output};

fn commit_roast(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_commit-roast"))
        .args(args)
        .output()
        .expect("commit-roast should start")
}

fn stdout(args: &[&str]) -> String {
    let output = commit_roast(args);
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("output should be UTF-8")
}

#[test]
fn roasts_a_bad_message() {
    let text = stdout(&["fix stuff"]);

    assert!(text.starts_with("Score: 2/10\n\"fix stuff\". "), "{text}");
    assert!(text.contains("\n- Too vague"), "{text}");
    assert!(text.contains("\n- No type"), "{text}");
}

#[test]
fn praises_a_good_message() {
    let text = stdout(&["feat: add login page"]);

    assert!(text.starts_with("Score: 10/10\n"), "{text}");
    assert!(!text.contains("\n- "), "{text}");
}

#[test]
fn handles_an_empty_message() {
    assert!(stdout(&[""]).starts_with("Score: 0/10\n"));
}

#[test]
fn does_not_print_control_characters_from_the_message() {
    assert!(!stdout(&["fix \u{1b}[31mstuff"]).contains('\u{1b}'));
}

#[test]
fn prints_its_version() {
    let text = stdout(&["--version"]);

    assert_eq!(
        text.trim(),
        concat!("commit-roast ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn fails_without_a_message() {
    let output = commit_roast(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage"));
}
