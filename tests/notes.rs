use commit_roast::{Change, ChangeKind, Hints, generate};

fn edit(path: &str, patch: &str) -> Change {
    Change {
        patch: patch.to_string(),
        ..Change::new(ChangeKind::Modified, path)
    }
}

fn message(changes: &[Change]) -> String {
    generate(changes, &Hints::default()).expect("there should be a message")
}

/// Writes a message for one new comment inside a function.
fn message_for(comment: &str) -> String {
    message(&[edit(
        "src/auth/login.ts",
        &format!("@@ -4,0 +5,2 @@ function login(user) {{\n+  {comment}\n+  x();\n"),
    )])
}

const NAMES_ONLY: &str = "chore(auth): update login\n\n- Update login.ts: change login";

#[test]
fn explains_an_edit_with_its_new_comments() {
    let route = "@@ -9 +9,5 @@ export async function POST(req) {\n-    send();\n\
        +    // Fail before writing the Sheet row, so the applicant can safely try again.\n\
        +    if (missing) {\n+      throw new Error(\"No documents\");\n+    }\n";
    let last = "@@ -20,0 +25,3 @@ export async function POST(req) {\n\
        +    // Sent last, so nobody is told an unsaved\n\
        +    // application was received.\n+    send();\n";
    let changes = [
        edit(
            "scripts/test-order.mjs",
            "@@ -1,0 +2 @@\n+// The applicant is only told after the save.\n",
        ),
        edit(
            "src/app/api/apply/diploma/route.ts",
            &[route, last].concat(),
        ),
        edit("src/app/api/apply/route.ts", route),
    ];
    assert_eq!(
        message(&changes),
        "fix(apply): fail before writing the Sheet row\n\
         \n\
         - Fail before writing the Sheet row, so the applicant can safely try again\n\
         - Sent last, so nobody is told an unsaved application was received\n\
         - Update test-order.mjs"
    );
}

#[test]
fn a_comment_can_be_the_whole_message() {
    assert_eq!(
        message_for("// Skip users without a name."),
        "chore(auth): skip users without a name"
    );
}

#[test]
fn comments_that_describe_no_behavior_stay_below_the_subject() {
    assert_eq!(
        message_for("// The server needs a moment to start."),
        "chore(auth): update login\n\n- The server needs a moment to start"
    );
    // "It" would mean nothing in a subject.
    assert_eq!(
        message_for("// Keep it open for the next request."),
        "chore(auth): update login\n\n- Keep it open for the next request"
    );
}

#[test]
fn uses_only_the_first_sentence() {
    assert_eq!(
        message_for("// The timer is a fallback (e.g. a hidden tab). It runs once."),
        "chore(auth): update login\n\n- The timer is a fallback (e.g. a hidden tab)"
    );
}

#[test]
fn ignores_comments_that_explain_nothing() {
    for comment in [
        "// Login",
        "// TODO check the password again",
        "// return check(user) and stop there",
        "// Skip users when user.name === null",
        "// Password for staging: hunter2 is fine",
        "/// Skip users without a name.",
        "// Skip key ghp_aB3dE5fG7hI9jK1lM3nO5pQ7rS9tU1vW3xY5 for now",
    ] {
        assert_eq!(message_for(comment), NAMES_ONLY, "{comment}");
    }
}

#[test]
fn ignores_comments_that_only_moved() {
    let patch = "@@ -4 +3,0 @@ function login(user) {\n-  // Skip users without a name.\n\
        @@ -9,0 +9 @@ function login(user) {\n+    // Skip users without a name.\n";
    assert_eq!(message(&[edit("src/auth/login.ts", patch)]), NAMES_ONLY);
}

#[test]
fn new_error_handling_is_a_fix() {
    let patch = "@@ -4,0 +5 @@ def login(user):\n+    raise ValueError(user)\n";
    let text = message(&[edit("src/auth/login.py", patch)]);
    assert!(text.starts_with("fix(auth): update login\n"), "{text}");

    let patch =
        "@@ -4 +4 @@ def login(user):\n-    raise ValueError()\n+    raise ValueError(user)\n";
    let text = message(&[edit("src/auth/login.py", patch)]);
    assert!(text.starts_with("chore(auth): update login\n"), "{text}");
}

fn migration(path: &str, header: &str) -> Change {
    Change {
        patch: format!("@@ -0,0 +1,2 @@\n+-- {header}\n+UPDATE roles SET x = 1;\n"),
        ..Change::new(ChangeKind::Added, path)
    }
}

#[test]
fn a_migration_says_what_changed() {
    let changes = [
        migration(
            "drizzle/0023_course_lead_payments_view_only.sql",
            "Course leads may view payments but not create or delete them\n+-- (docs/roles.md, section 6). Safe to run again.",
        ),
        edit(
            "src/app/api/payments/route.ts",
            "@@ -1,0 +2 @@ export async function GET() {\n+    permissions,\n",
        ),
        edit(
            "src/features/payments/client.ts",
            "@@ -1,0 +2 @@\n+export type PaymentPermissions = Infer<typeof schema>;\n",
        ),
        edit(
            "src/features/role-permissions/permissions.ts",
            "@@ -9 +9 @@ export const ROLES = {\n-  \"course-lead\": [\"read\", \"create\"],\n+  \"course-lead\": [\"read\"],\n",
        ),
    ];
    assert_eq!(
        message(&changes),
        "fix(payments): make course lead payments view-only\n\
         \n\
         - Course leads may view payments but not create or delete them\n\
         - Update client.ts: add PaymentPermissions\n\
         - Update permissions.ts: change ROLES\n\
         - Update route.ts: change GET\n\
         - Add 0023_course_lead_payments_view_only.sql"
    );
}

#[test]
fn only_a_meaningful_migration_name_is_the_subject() {
    let code = "@@ -1,0 +2 @@ function login(user) {\n+  count(attempts);\n";
    for (path, subject) in [
        (
            "db/0004_login_attempts.sql",
            "feat(auth): add login attempts",
        ),
        (
            "db/0004_drop_login_attempts.sql",
            "refactor(auth): drop login attempts",
        ),
        (
            "prisma/migrations/20260101_login_attempts/migration.sql",
            "feat(auth): add login attempts",
        ),
        (
            "db/0004_fat_captain_america.sql",
            "chore(auth): update login",
        ),
    ] {
        let text = message(&[migration(path, "x"), edit("src/auth/login.ts", code)]);
        assert_eq!(text.lines().next(), Some(subject), "{path}");
    }
}
