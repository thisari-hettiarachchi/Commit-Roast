mod common;

use commit_roast::{Change, ChangeKind, Hints, generate, split};
use common::{commit_roast, empty_repo, git, stdout, write};

fn edit(path: &str, line: &str) -> Change {
    Change {
        patch: format!("@@ -1,0 +2 @@\n+{line}\n"),
        ..Change::new(ChangeKind::Modified, path)
    }
}

/// Returns the first line for a change inside `login.ts`.
fn subject(hints: Hints) -> String {
    let message = generate(&[edit("src/auth/login.ts", "  x")], &hints).unwrap();
    message.lines().next().unwrap().to_string()
}

fn on_branch(branch: &str) -> String {
    subject(Hints {
        branch,
        ..Hints::default()
    })
}

fn because(reason: &str) -> String {
    subject(Hints {
        reason,
        ..Hints::default()
    })
}

#[test]
fn the_branch_name_gives_the_type() {
    assert_eq!(subject(Hints::default()), "chore(auth): update login");
    for (branch, kind) in [
        ("fix/login-crash", "fix"),
        ("hotfix/2.1", "fix"),
        ("Bugfix/empty-name", "fix"),
        ("feat/login", "feat"),
        ("thisari/feature/login", "feat"),
        ("refactor/auth", "refactor"),
        // These say nothing about the change.
        ("main", "chore"),
        ("release/fix", "chore"),
        // The files show that this is not only docs.
        ("docs/login", "chore"),
    ] {
        assert_eq!(
            on_branch(branch),
            format!("{kind}(auth): update login"),
            "{branch}"
        );
    }
}

#[test]
fn the_reason_can_say_that_it_is_a_fix() {
    assert_eq!(
        because("Login crashed without a password"),
        "fix(auth): update login"
    );
    assert_eq!(because("the total was wrong."), "fix(auth): update login");
    assert_eq!(because("Users asked for it"), "chore(auth): update login");
}

#[test]
fn a_chosen_type_always_wins() {
    let hints = Hints {
        kind: Some("perf"),
        reason: "it was a bug",
        branch: "feat/login",
    };
    assert_eq!(subject(hints), "perf(auth): update login");
}

#[test]
fn files_say_more_than_the_branch() {
    let hints = Hints {
        branch: "fix/login",
        ..Hints::default()
    };
    let message = generate(&[edit("README.md", "x")], &hints).unwrap();
    assert!(message.starts_with("docs: update README"), "{message}");
}

#[test]
fn the_reason_stands_between_the_subject_and_the_list() {
    let hints = Hints {
        reason: "  Login crashed\n without a password. ",
        ..Hints::default()
    };
    let one = [edit("src/auth/login.ts", "  x")];
    assert_eq!(
        generate(&one, &hints).unwrap(),
        "fix(auth): update login\n\nLogin crashed without a password."
    );

    let two = [one[0].clone(), edit("tests/login.test.ts", "x")];
    assert_eq!(
        generate(&two, &hints).unwrap(),
        "fix(auth): update login\n\nLogin crashed without a password.\n\n\
         - Update login.ts\n- Update login.test.ts"
    );
}

#[test]
fn hints_are_about_the_code_when_files_are_split() {
    let changes = [edit("README.md", "x"), edit("src/auth/login.ts", "  x")];
    let hints = Hints {
        kind: Some("fix"),
        reason: "It crashed",
        ..Hints::default()
    };
    let messages: Vec<_> = split(&changes, &hints)
        .into_iter()
        .map(|part| part.message)
        .collect();
    assert_eq!(
        messages,
        [
            "fix(auth): update login\n\nIt crashed",
            "docs: update README"
        ]
    );

    // Without code, they are about all of it.
    let changes = [
        edit("README.md", "x"),
        edit(".github/workflows/ci.yml", "x"),
    ];
    let parts = split(&changes, &hints);
    assert!(
        parts
            .iter()
            .all(|part| part.message.ends_with("It crashed"))
    );
}

#[test]
fn the_program_reads_the_branch_and_the_options() {
    let repo = empty_repo("hints");
    git(&repo, &["symbolic-ref", "HEAD", "refs/heads/fix/login"]);
    write(&repo, "src/auth/login.ts", "");
    git(&repo, &["add", "."]);

    assert_eq!(stdout(&repo, &["generate"]).trim(), "fix(auth): add login");
    let options = ["generate", "--type", "feat", "--why=-- asked for"];
    let text = stdout(&repo, &options).replace("\r\n", "\n");
    assert_eq!(text, "feat(auth): add login\n\n-- asked for\n");

    let output = commit_roast(&repo, &["generate", "--type", "nonsense"]);
    assert_eq!(output.status.code(), Some(2));

    // Works without a branch too.
    git(&repo, &["commit", "-m", "x"]);
    git(&repo, &["switch", "--detach"]);
    write(&repo, "src/auth/token.ts", "");
    git(&repo, &["add", "."]);
    assert_eq!(stdout(&repo, &["generate"]).trim(), "feat(auth): add token");
}
