use commit_roast::{Change, ChangeKind, check, suggest};

fn changes(kind: ChangeKind, paths: &[&str]) -> Vec<Change> {
    paths
        .iter()
        .map(|path| Change {
            kind,
            path: path.to_string(),
        })
        .collect()
}

/// Suggests a message for modified files and checks that it has no problems.
#[track_caller]
fn assert_suggests(message: &str, paths: &[&str], expected: &str) {
    assert_suggests_for(message, &changes(ChangeKind::Modified, paths), expected);
}

#[track_caller]
fn assert_suggests_for(message: &str, changes: &[Change], expected: &str) {
    let suggestion = suggest(message, changes);
    assert_eq!(
        suggestion.as_deref(),
        Some(expected),
        "message: {message:?}"
    );
    assert_eq!(check(expected), []);
}

#[test]
fn good_messages_need_no_suggestion() {
    let changes = changes(ChangeKind::Modified, &["src/auth/login.rs"]);
    assert_eq!(suggest("feat: add login page", &changes), None);
}

#[test]
fn tidies_messages_that_say_something() {
    assert_suggests("add login page", &[], "feat: add login page");
    assert_suggests("Added login page.", &[], "feat: add login page");
    assert_suggests("feat: added login page", &[], "feat: add login page");
    assert_suggests(
        "fix(auth)!: Drops old tokens.",
        &[],
        "fix(auth)!: drop old tokens",
    );
    assert_suggests("fix login crash", &[], "fix: resolve login crash");
    assert_suggests("fix: LOGIN PAGE CRASH", &[], "fix: login page crash");
    assert_suggests("README needs a logo", &[], "docs: README needs a logo");
    assert_suggests("renamed user model", &[], "refactor: rename user model");
}

#[test]
fn turns_an_unknown_label_into_a_type_or_scope() {
    assert_suggests(
        "login: add remember me box",
        &[],
        "feat(login): add remember me box",
    );
    assert_suggests(
        "hotfix: handle expired tokens",
        &[],
        "fix: handle expired tokens",
    );
    assert_suggests("WIP: add login page", &[], "feat: add login page");
}

#[test]
fn describes_the_changed_files_when_the_message_does_not() {
    assert_suggests(
        "fix stuff",
        &["src/auth/login.rs"],
        "fix(auth): update login",
    );
    assert_suggests("fix: stuff", &["src/auth/login.rs"], "fix: update login");
    assert_suggests("", &["src/auth/login.rs"], "chore(auth): update login");
    assert_suggests(
        "css",
        &["src/theme/colors.css"],
        "chore(theme): update colors",
    );
    assert_suggests(
        "wip",
        &["src/auth/login.rs", "src/auth/session.rs"],
        "chore(auth): update login and session",
    );
    assert_suggests(
        "wip",
        &["src/a/one.rs", "src/b/two.rs", "src/c/three.rs"],
        "chore: update one and 2 other files",
    );
}

#[test]
fn uses_what_happened_to_the_files() {
    let paths = &["src/auth/login.rs"];
    for (kind, expected) in [
        (ChangeKind::Added, "feat(auth): add login"),
        (ChangeKind::Deleted, "refactor(auth): remove login"),
        (ChangeKind::Renamed, "refactor(auth): rename login"),
    ] {
        assert_suggests_for("stuff", &changes(kind, paths), expected);
    }
}

#[test]
fn picks_the_type_from_the_files() {
    assert_suggests("fix stuff", &["README.md"], "docs: update README");
    assert_suggests("update", &["docs/design.md"], "docs: update design");
    assert_suggests(
        "update",
        &["tests/auth/login.rs"],
        "test(auth): update login",
    );
    assert_suggests("update", &["src/login.test.ts"], "test: update login.test");
    assert_suggests("update", &[".github/workflows/ci.yml"], "ci: update ci.yml");
    assert_suggests(
        "update",
        &["Cargo.toml", "Cargo.lock"],
        "build: update Cargo.toml",
    );
    assert_suggests("update", &["Cargo.lock"], "build: update Cargo.lock");
}

#[test]
fn keeps_the_file_name_when_the_stem_says_nothing() {
    assert_suggests("fix it", &["src/auth/mod.rs"], "fix(auth): update mod.rs");
    assert_suggests("fix it", &["src/test.rs"], "fix: update test.rs");
}

#[test]
fn gives_up_when_it_has_nothing_useful_to_say() {
    assert_eq!(suggest("fix stuff", &[]), None);
    assert_eq!(suggest("", &[]), None);
    assert_eq!(suggest("css", &[]), None);
    assert_eq!(suggest(&format!("add {}", "x".repeat(80)), &[]), None);
}
