mod common;

use commit_roast::{Change, ChangeKind, Hints, Part};
use common::{commit_roast, empty_repo, git, stdout, write};
use serde_json::{Value, json};

fn split(changes: &[Change]) -> Vec<Part> {
    commit_roast::split(changes, &Hints::default())
}

fn edit(path: &str, line: &str) -> Change {
    Change {
        patch: format!("@@ -1,0 +2 @@\n+{line}\n"),
        ..Change::new(ChangeKind::Modified, path)
    }
}

/// Returns the files of each suggested commit.
fn parts(changes: &[Change]) -> Vec<Vec<String>> {
    split(changes).into_iter().map(|part| part.files).collect()
}

fn parts_of(paths: &[&str]) -> Vec<Vec<String>> {
    let changes: Vec<_> = paths.iter().map(|path| edit(path, "x")).collect();
    parts(&changes)
}

#[track_caller]
fn assert_together(paths: &[&str]) {
    assert!(parts_of(paths).is_empty(), "{:?}", parts_of(paths));
}

#[test]
fn separates_docs_from_code() {
    let changes = [
        edit("README.md", "## Install"),
        edit("src/auth/login.ts", "export function login() {}"),
    ];
    let found = split(&changes);
    let messages: Vec<_> = found.iter().map(|part| part.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "feat(auth): add login",
            "docs: update README\n\n- Update README.md: add \"Install\" section",
        ]
    );
    assert_eq!(found[0].files, ["src/auth/login.ts"]);
    assert_eq!(found[1].files, ["README.md"]);
}

#[test]
fn separates_ci_from_the_rest() {
    assert_eq!(
        parts_of(&[".github/workflows/ci.yml", "README.md", "src/a.rs"]),
        [["src/a.rs"], ["README.md"], [".github/workflows/ci.yml"]]
    );
}

#[test]
fn separates_unrelated_areas_of_the_code() {
    assert_eq!(
        parts_of(&[
            "src/auth/login.ts",
            "src/billing/invoice.ts",
            "src/auth/token.ts"
        ]),
        [
            vec!["src/auth/login.ts", "src/auth/token.ts"],
            vec!["src/billing/invoice.ts"],
        ]
    );
}

#[test]
fn keeps_what_belongs_to_the_code() {
    assert_together(&[
        "src/auth/login.ts",
        "tests/login.test.ts",
        "package.json",
        "package-lock.json",
        ".gitignore",
    ]);
    // The readme of a folder describes the code in it.
    assert_together(&["backend/README.md", "backend/app/setup.py"]);
}

#[test]
fn tests_follow_the_code_they_test() {
    assert_eq!(
        parts_of(&[
            "src/auth/login.ts",
            "src/billing/invoice.ts",
            "tests/invoice.test.ts",
            "tests/helpers.ts",
        ]),
        [
            vec!["src/auth/login.ts"],
            vec!["src/billing/invoice.ts", "tests/invoice.test.ts"],
            vec!["tests/helpers.ts"],
        ]
    );
}

#[test]
fn keeps_code_together_if_it_could_be_connected() {
    // Kinds of code, not separate tasks.
    assert_together(&["src/models/user.ts", "src/routes/signup.ts"]);
    // Nothing shows where the second file belongs.
    assert_together(&["src/auth/login.ts", "src/main.ts"]);
    // The same name in two areas.
    assert_together(&["frontend/login.tsx", "backend/login.py"]);

    let changes = [
        edit(
            "src/auth/login.ts",
            "import { total } from '../billing/invoice';",
        ),
        edit("src/billing/invoice.ts", "x"),
    ];
    assert!(parts(&changes).is_empty());
}

#[test]
fn a_change_everywhere_is_one_commit() {
    assert_together(&["a1/a.ts", "b1/b.ts", "c1/c.ts", "d1/d.ts", "e1/e.ts"]);
}

#[test]
fn small_commits_stay_as_they_are() {
    assert_together(&[]);
    assert_together(&["README.md"]);
    assert_together(&["README.md", "docs/guide.md"]);
}

#[test]
fn a_moved_file_takes_its_old_path_along() {
    let moved = Change {
        old_path: Some("src/old/login.ts".to_string()),
        ..Change::new(ChangeKind::Renamed, "src/auth/login.ts")
    };
    let found = split(&[moved, edit("README.md", "x")]);
    assert_eq!(found[0].files, ["src/auth/login.ts"]);
    assert_eq!(found[0].paths, ["src/auth/login.ts", "src/old/login.ts"]);
}

#[test]
fn the_program_suggests_a_split() {
    let repo = empty_repo("split");
    write(&repo, "README.md", "# App\n");
    write(&repo, "src/auth/login.ts", "");
    git(&repo, &["add", "."]);

    let output = commit_roast(&repo, &["generate"]);
    let tip = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        tip.replace("\r\n", "\n"),
        "Tip: this looks like 2 commits:\n\
         - feat(auth): add login (src/auth/login.ts)\n\
         - docs: add README (README.md)\n"
    );
    assert!(!String::from_utf8(output.stdout).unwrap().contains("Tip"));

    let json: Value = serde_json::from_str(&stdout(&repo, &["generate", "--json"])).unwrap();
    assert_eq!(
        json["parts"][1],
        json!({
            "message": "docs: add README",
            "files": ["README.md"],
            "paths": ["README.md"],
        })
    );
}
