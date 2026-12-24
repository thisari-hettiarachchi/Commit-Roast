use std::process::{Command, Output};

fn commit_roast(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_commit-roast"))
        .args(args)
        .output()
        .expect("commit-roast should start")
}

#[test]
fn accepts_a_message() {
    let output = commit_roast(&["fix stuff"]);

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("fix stuff"));
}

#[test]
fn prints_its_version() {
    let output = commit_roast(&["--version"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        concat!("commit-roast ", env!("CARGO_PKG_VERSION")),
    );
}

#[test]
fn fails_without_a_message() {
    let output = commit_roast(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage"));
}
