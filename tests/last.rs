mod common;

use common::{empty_folder, empty_repo, error, git, stdout, write};

#[test]
fn roasts_the_last_commit_and_uses_its_files() {
    let repo = empty_repo("last");
    write(&repo, "src/auth/login.rs", "");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "wip"]);
    write(&repo, "src/other/staged.rs", "");
    git(&repo, &["add", "."]);

    let text = stdout(&repo, &["last"]);

    assert!(text.starts_with("Score: 2/10\n\"wip\". "), "{text}");
    assert!(text.ends_with("\nTry: feat(auth): add login\n"), "{text}");
}

#[test]
fn skips_merge_commits() {
    let repo = empty_repo("last-merge");
    let commit = |message| git(&repo, &["commit", "--allow-empty", "-m", message]);
    commit("feat: start project");
    git(&repo, &["switch", "--quiet", "-c", "topic"]);
    commit("wip");
    git(&repo, &["switch", "--quiet", "-"]);
    git(&repo, &["merge", "--no-ff", "--no-edit", "topic"]);

    let text = stdout(&repo, &["last"]);

    assert!(text.contains("\"wip\"."), "{text}");
    assert!(!text.contains("Tip: "), "{text}");
}

#[test]
fn explains_what_is_missing() {
    let no_repo = error(&empty_folder("last-no-repo"), &["last"]);
    assert!(no_repo.contains("not inside a Git repository"), "{no_repo}");

    let no_commits = error(&empty_repo("last-no-commits"), &["last"]);
    assert!(no_commits.contains("no commits"), "{no_commits}");
}
