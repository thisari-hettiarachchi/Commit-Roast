mod common;

use std::fs;

use common::{empty_folder, empty_repo, error, git, stdout, write};

const HOOK: &str = ".git/hooks/commit-msg";

#[test]
fn roasts_new_commits_without_blocking_them() {
    let repo = empty_repo("hook-commit");
    stdout(&repo, &["install"]);
    write(&repo, "src/auth/login.rs", "");
    git(&repo, &["add", "."]);

    let text = git(&repo, &["commit", "-m", "wip"]);

    assert!(text.contains("Score: 2/10"), "{text}");
    assert!(text.contains("Try: feat(auth): add login"), "{text}");
    assert_eq!(git(&repo, &["log", "-1", "--format=%s"]), "wip\n");
}

#[test]
fn stays_quiet_when_git_writes_the_message() {
    let repo = empty_repo("hook-generated");
    git(
        &repo,
        &["commit", "--allow-empty", "-m", "feat: start project"],
    );
    stdout(&repo, &["install"]);

    let text = git(&repo, &["commit", "--allow-empty", "--fixup", "HEAD"]);

    assert!(!text.contains("Score"), "{text}");
}

#[test]
fn ignores_comments_and_the_diff_in_the_message_file() {
    let repo = empty_repo("hook-comments");
    write(
        &repo,
        "message",
        "# Please enter a message\nfeat: add login page\n# On branch main\n",
    );
    let text = stdout(&repo, &["hook", "message"]);
    assert!(text.contains("\"feat: add login page\"."), "{text}");

    write(
        &repo,
        "message",
        "\n# ------------------------ >8 ------------------------\ndiff --git a/a b/a\n",
    );
    assert_eq!(stdout(&repo, &["hook", "message"]), "");
}

#[test]
fn install_can_run_twice_and_uninstall_removes_the_hook() {
    let repo = empty_repo("hook-twice");
    write(&repo, "src/main.rs", "");

    stdout(&repo, &["install"]);
    // Must find the hooks folder from inside another folder.
    stdout(&repo.join("src"), &["install"]);
    assert!(repo.join(HOOK).exists());

    stdout(&repo, &["uninstall"]);
    assert!(!repo.join(HOOK).exists());
    assert!(error(&repo, &["uninstall"]).contains("not installed"));
}

#[test]
fn never_touches_a_hook_it_did_not_write() {
    let repo = empty_repo("hook-foreign");
    let foreign = "#!/bin/sh\nexit 0\n";
    write(&repo, HOOK, foreign);

    assert!(error(&repo, &["install"]).contains("already has"));
    assert!(error(&repo, &["uninstall"]).contains("did not write"));
    assert_eq!(fs::read_to_string(repo.join(HOOK)).unwrap(), foreign);
}

#[test]
fn never_touches_its_own_hook_after_someone_edits_it() {
    let repo = empty_repo("hook-edited");
    stdout(&repo, &["install"]);
    let edited = fs::read_to_string(repo.join(HOOK)).unwrap() + "npm test\n";
    write(&repo, HOOK, &edited);

    error(&repo, &["install"]);
    error(&repo, &["uninstall"]);
    assert_eq!(fs::read_to_string(repo.join(HOOK)).unwrap(), edited);
}

#[test]
fn does_not_install_into_a_custom_hooks_folder() {
    let repo = empty_repo("hook-custom");
    git(&repo, &["config", "core.hooksPath", "shared"]);

    assert!(error(&repo, &["install"]).contains("core.hooksPath"));
    assert!(!repo.join("shared").exists());
}

#[test]
fn install_needs_a_repository() {
    let text = error(&empty_folder("hook-no-repo"), &["install"]);

    assert!(text.contains("not inside a Git repository"), "{text}");
}
