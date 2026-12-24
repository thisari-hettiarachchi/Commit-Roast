use commit_roast::{Change, ChangeKind, Hints};

fn generate(changes: &[Change]) -> Option<String> {
    commit_roast::generate(changes, &Hints::default())
}

fn change(kind: ChangeKind, path: &str, patch: &str) -> Change {
    Change {
        patch: patch.to_string(),
        ..Change::new(kind, path)
    }
}

/// Checks the list below the subject for one modified file.
#[track_caller]
fn assert_detail(path: &str, patch: &str, expected: &str) {
    // A second file keeps the list from being left out as a repeat.
    let changes = [
        change(ChangeKind::Modified, path, patch),
        change(ChangeKind::Deleted, "zzz.bin", ""),
    ];
    let message = generate(&changes).expect("there should be a message");
    assert!(
        message.lines().any(|line| line == format!("- {expected}")),
        "expected {expected:?} in:\n{message}"
    );
}

#[test]
fn lists_what_changed_in_every_file() {
    let changes = [
        change(
            ChangeKind::Modified,
            "backend/README.md",
            "@@ -5,0 +6,3 @@ Backend\n+## Quick start\n+\n+Run setup.cmd.\n",
        ),
        change(
            ChangeKind::Added,
            "backend/app/setup.py",
            "@@ -0,0 +1,4 @@\n+def create_env():\n+    pass\n+def install_packages():\n+    pass\n",
        ),
        change(
            ChangeKind::Added,
            "backend/setup.cmd",
            "@@ -0,0 +1,2 @@\n+@echo off\n+python app\\setup.py\n",
        ),
        change(
            ChangeKind::Added,
            "backend/start.cmd",
            "@@ -0,0 +1 @@\n+python -m app\n",
        ),
    ];

    assert_eq!(
        generate(&changes).as_deref(),
        Some(
            "feat(backend): add setup.py, setup.cmd and start.cmd\n\
             \n\
             - Add setup.py: create_env and install_packages\n\
             - Add setup.cmd\n\
             - Add start.cmd\n\
             - Update README.md: add \"Quick start\" section"
        )
    );
}

#[test]
fn names_added_removed_and_changed_code() {
    assert_detail(
        "src/login.ts",
        "@@ -1 +1 @@\n-function check(a) {\n+function check(a, b) {\n@@ -9 +8,0 @@\n-function old() {\n@@ -20,0 +20 @@\n+export function verify() {\n",
        "Update login.ts: add verify, remove old, change check",
    );
}

#[test]
fn names_the_function_around_an_edit() {
    assert_detail(
        "src/login.py",
        "@@ -4 +4 @@ def login(user):\n-    return False\n+    return user.ok\n",
        "Update login.py: change login",
    );
    assert_detail(
        "src/cli.rs",
        "@@ -4 +4 @@ impl Display for Cli {\n-    x\n+    y\n",
        "Update cli.rs: change Cli",
    );
    // Not indented, so this is below the function and not inside it.
    assert_detail(
        "src/login.py",
        "@@ -4,0 +5 @@ def login(user):\n+LIMIT = 3\n",
        "Update login.py",
    );
}

#[test]
fn names_settings_and_packages_without_their_values() {
    assert_detail(
        "package.json",
        "@@ -5 +5,2 @@\n-    \"react\": \"^18.0.0\"\n+    \"react\": \"^19.0.0\",\n+    \"zod\": \"^4.0.0\"\n",
        "Update package.json: add zod, change react",
    );
    assert_detail(
        "Cargo.toml",
        "@@ -5,0 +6 @@ clap = \"4\"\n+serde = \"1\"\n",
        "Update Cargo.toml: add serde",
    );
    assert_detail(
        "config/app.yml",
        "@@ -5 +5 @@\n-  password: hunter2\n+  password: hunter3\n",
        "Update app.yml: change password",
    );
    // Only the comma is new, so nothing happened to "react".
    assert_detail(
        "package.json",
        "@@ -5 +5,2 @@\n-    \"react\": \"^18.0.0\"\n+    \"react\": \"^18.0.0\",\n+    \"zod\": \"^4.0.0\"\n",
        "Update package.json: add zod",
    );
}

#[test]
fn names_document_sections_and_styles() {
    assert_detail(
        "docs/guide.md",
        "@@ -1 +1,5 @@\n-## Old part\n+## New part ##\n+```sh\n+## not a heading\n+```\n",
        "Update guide.md: add \"New part\" section, remove \"Old part\" section",
    );
    assert_detail(
        "app.css",
        "@@ -1,0 +2,3 @@\n+.login-form {\n+  color: red;\n+}\n+@media print {\n",
        "Update app.css: add .login-form",
    );
}

#[test]
fn only_names_the_file_when_there_is_nothing_else_to_name() {
    assert_detail(
        "notes.txt",
        "@@ -1,2 +1 @@\n-a\n-b\n+c\n",
        "Update notes.txt",
    );
    assert_detail("logo.png", "", "Update logo.png");
}

#[test]
fn shows_where_a_file_was_moved_from() {
    let renamed = |from: &str, to: &str| Change {
        old_path: Some(from.to_string()),
        ..Change::new(ChangeKind::Renamed, to)
    };
    let changes = [
        renamed("src/a.rs", "src/session.rs"),
        renamed("src/user.rs", "src/model/user.rs"),
    ];
    let message = generate(&changes).unwrap();

    assert!(
        message.contains("\n- Rename a.rs to session.rs\n"),
        "{message}"
    );
    assert!(
        message.ends_with("\n- Move src/user.rs to src/model/user.rs"),
        "{message}"
    );
}

#[test]
fn uses_full_paths_when_names_repeat() {
    let changes = [
        change(ChangeKind::Added, "a/index.ts", ""),
        change(ChangeKind::Added, "b/index.ts", ""),
    ];
    let message = generate(&changes).unwrap();

    assert!(
        message.contains("- Add a/index.ts\n- Add b/index.ts"),
        "{message}"
    );
}

#[test]
fn keeps_long_lists_short() {
    let many: Vec<_> = (0..15)
        .map(|n| change(ChangeKind::Added, &format!("src/part{n}.rs"), ""))
        .collect();
    let message = generate(&many).unwrap();

    assert!(
        message.starts_with("feat: add part0, part1 and 13 other files\n"),
        "{message}"
    );
    assert!(message.ends_with("\n- Change 5 other files"), "{message}");
    assert_eq!(message.lines().count(), 2 + 11);

    assert_detail(
        "a.py",
        "@@ -0,0 +1,5 @@\n+def one():\n+def two():\n+def three():\n+def four():\n+def five():\n",
        "Update a.py: add one, two, three and 2 more",
    );
}

#[test]
fn leaves_out_a_list_that_only_repeats_the_subject() {
    let changes = [change(ChangeKind::Added, "src/auth/login.rs", "")];
    assert_eq!(generate(&changes).as_deref(), Some("feat(auth): add login"));

    let changes = [change(
        ChangeKind::Modified,
        "src/auth/login.rs",
        "@@ -0,0 +1 @@\n+fn check() {\n",
    )];
    assert_eq!(generate(&changes).as_deref(), Some("feat(auth): add check"));
}

#[test]
fn has_no_message_without_files() {
    assert_eq!(generate(&[]), None);
}

#[test]
fn leaves_out_tests_inside_code_files() {
    assert_detail(
        "src/login.rs",
        "@@ -9,0 +10,3 @@\n+fn check() {\n+#[test]\n+fn it_checks() {\n",
        "Update login.rs: add check",
    );
}

#[test]
fn does_not_call_unrelated_things_renamed() {
    assert_detail(
        "docs/guide.md",
        "@@ -1 +1 @@\n-## Settings\n+## Colours\n",
        "Update guide.md: add \"Colours\" section, remove \"Settings\" section",
    );
    assert_detail(
        "src/login.rs",
        "@@ -1 +1 @@\n-fn one() {\n+fn two() {\n",
        "Update login.rs: add two, remove one",
    );
}

#[test]
fn shows_fewer_names_when_they_are_long() {
    assert_detail(
        "tests/login.rs",
        "@@ -0,0 +1,3 @@\n+fn refuses_a_password_that_is_too_short() {\n+fn accepts_a_long_password() {\n+fn ok() {\n",
        "Update login.rs: add refuses_a_password_that_is_too_short and 2 more",
    );
}

#[test]
fn a_new_public_name_is_the_subject_when_code_is_replaced() {
    let changes = [change(
        ChangeKind::Modified,
        "src/roasts.rs",
        "@@ -1 +1,3 @@\n-fn lines() {\n+pub enum Spice {\n+fn mild() {\n",
    )];
    assert_eq!(
        generate(&changes).as_deref(),
        Some("feat: add Spice\n\n- Update roasts.rs: add Spice and mild, remove lines")
    );
}
