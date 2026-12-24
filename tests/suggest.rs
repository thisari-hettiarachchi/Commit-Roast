use commit_roast::{Change, ChangeKind, check, suggest};

fn changes(kind: ChangeKind, paths: &[&str]) -> Vec<Change> {
    paths.iter().map(|path| Change::new(kind, *path)).collect()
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

fn modified(path: &str, patch: &str) -> Change {
    Change {
        patch: patch.to_string(),
        ..Change::new(ChangeKind::Modified, path)
    }
}

/// Suggests a message for one modified file with this patch.
#[track_caller]
fn assert_patch(path: &str, patch: &str, expected: &str) {
    assert_suggests_for("stuff", &[modified(path, patch)], expected);
}

#[test]
fn names_what_the_code_adds_removes_or_renames() {
    let path = "src/auth/login.rs";
    assert_patch(
        path,
        "@@ -1,0 +2,3 @@\n+pub fn validate_password(password: &str) -> bool {\n+    true\n+}\n",
        "feat(auth): add validate_password",
    );
    assert_patch(
        path,
        "-fn old_check() {\n-}\n",
        "refactor(auth): remove old_check",
    );
    assert_patch(
        path,
        "-fn check(a: u8) {\n+fn verify(a: u8) {\n",
        "refactor(auth): rename check to verify",
    );
}

#[test]
fn understands_common_languages() {
    for (path, line, name) in [
        (
            "a.ts",
            "export default async function loadUser() {",
            "loadUser",
        ),
        (
            "a.tsx",
            "export const LoginForm = ({ user }: Props) => {",
            "LoginForm",
        ),
        ("a.js", "class Session extends Base {", "Session"),
        ("a.ts", "export interface UserProfile {", "UserProfile"),
        ("a.py", "    async def fetch_user(self):", "fetch_user"),
        ("a.go", "func (s *Server) Start(port int) error {", "Start"),
        ("a.java", "public final class TokenStore {", "TokenStore"),
        ("a.kt", "fun parseToken(text: String) {", "parseToken"),
        ("a.rs", "pub(crate) enum Level {", "Level"),
        ("a.rs", "pub const fn max_size() -> usize {", "max_size"),
    ] {
        assert_patch(path, &format!("+{line}\n"), &format!("feat: add {name}"));
    }
}

#[test]
fn does_not_guess_names_from_other_text() {
    for (path, line) in [
        ("page.rs", "// fn is a keyword"),
        ("page.rs", "    let class = 1;"),
        ("page.py", "    class of things that work"),
        ("page.py", "    def __init__(self):"),
        ("page.ts", "    const inner = () => {"),
        ("page.ts", "const limit = 10;"),
        ("page.css", "function fake() {"),
    ] {
        assert_patch(path, &format!("+{line}\n"), "chore: update page");
    }
}

#[test]
fn a_changed_signature_is_not_a_new_function() {
    assert_patch(
        "src/login.rs",
        "-fn check(a: u8) {\n+fn check(a: u8, b: u8) {\n",
        "chore: update login",
    );
}

#[test]
fn puts_public_names_first_and_counts_the_rest() {
    assert_patch(
        "a.rs",
        "+fn helper() {\n+pub fn login() {\n",
        "feat: add login and helper",
    );
    assert_patch(
        "a.rs",
        "+fn one() {\n+fn two() {\n+pub fn login() {\n",
        "feat: add login and 2 more",
    );
}

#[test]
fn names_code_instead_of_its_tests() {
    let code = modified("src/login.rs", "+fn check() {\n");
    let test = modified("tests/login.rs", "+fn checks_passwords() {\n");
    let inline = modified(
        "src/login.rs",
        "+fn check() {\n+#[test]\n+fn it_checks() {\n",
    );

    assert_suggests_for("stuff", &[test.clone(), code], "feat: add check");
    assert_suggests_for("stuff", &[inline], "feat: add check");
    assert_suggests_for("stuff", &[test], "test: add checks_passwords");
}

#[test]
fn falls_back_to_files_when_names_are_too_long() {
    let patch = format!("+fn {}() {{\n", "x".repeat(80));

    assert_patch("src/login.rs", &patch, "chore: update login");
}

#[test]
fn new_files_are_named_after_the_file() {
    let new = Change {
        patch: "+pub fn one() {\n+pub fn two() {\n".to_string(),
        ..Change::new(ChangeKind::Added, "src/auth/login.rs")
    };
    assert_suggests_for("", &[new], "feat(auth): add login");
}

#[test]
fn describes_the_code_and_not_the_files_around_it() {
    assert_suggests(
        "stuff",
        &[
            "Cargo.toml",
            "README.md",
            "src/auth/login.rs",
            "tests/login.rs",
        ],
        "chore(auth): update login",
    );
}

#[test]
fn a_new_code_file_is_the_main_point() {
    let changes = [
        Change::new(ChangeKind::Modified, "src/lib.rs"),
        Change::new(ChangeKind::Added, "src/auth/session.rs"),
        Change::new(ChangeKind::Added, "tests/session.rs"),
    ];
    assert_suggests_for("stuff", &changes, "feat(auth): add session");
}

#[test]
fn names_the_file_with_the_most_changes_first() {
    let changes = [
        modified("src/a/small.rs", "+x\n"),
        modified("src/b/large.rs", "+x\n+y\n-z\n"),
        modified("src/c/tiny.rs", ""),
    ];
    assert_suggests_for("stuff", &changes, "chore: update large and 2 other files");
}

#[test]
fn takes_the_type_from_a_new_file_over_edited_ones() {
    let changes = [
        Change::new(ChangeKind::Added, ".github/workflows/ci.yml"),
        Change::new(ChangeKind::Modified, "README.md"),
    ];
    assert_suggests_for("", &changes, "ci: add ci.yml");
}
