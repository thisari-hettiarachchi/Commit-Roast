//! Fake secrets are put together here, because GitHub rejects a push with text
//! that looks like a real one.

mod common;

use commit_roast::{Change, ChangeKind, find_secrets};
use common::{commit_roast, empty_repo, git, stdout, write};
use serde_json::Value;

/// Returns text such as "GitHub token" for one added line.
fn kinds(path: &str, line: &str) -> Vec<&'static str> {
    let change = Change {
        patch: format!("@@ -0,0 +1 @@\n+{line}\n"),
        ..Change::new(ChangeKind::Modified, path)
    };
    find_secrets(&[change])
        .iter()
        .map(|secret| secret.kind)
        .collect()
}

#[track_caller]
fn assert_found(line: &str, kind: &str) {
    assert_eq!(kinds("src/app.ts", line), [kind], "line: {line}");
}

#[track_caller]
fn assert_clean(line: &str) {
    assert_eq!(kinds("src/app.ts", line), [""; 0], "line: {line}");
}

fn github_token() -> String {
    format!("ghp_{}", "a1B2c3".repeat(6))
}

#[test]
fn finds_keys_of_known_services() {
    let body = "a1B2c3".repeat(8);
    assert_found(&format!("token = \"{}\"", github_token()), "GitHub token");
    assert_found(&format!("x: github_pat_{body}"), "GitHub token");
    assert_found(&format!("id = AKIA{}", "Z9Y8".repeat(4)), "AWS access key");
    assert_found(&format!("sk-ant-api03-{body}"), "Anthropic API key");
    assert_found(&format!("(\"sk-proj-{body}\")"), "OpenAI API key");
    assert_found(&format!("(\"sk-{body}\")"), "OpenAI API key");
    assert_found(&format!("sk_live_{body}"), "Stripe key");
    assert_found(&format!("xoxb-{body}"), "Slack token");
    assert_found(&format!("AIza{}", &body[..35]), "Google API key");
    assert_found(&format!("glpat-{}", &body[..20]), "GitLab token");
    assert_found(&format!("npm_{}", &body[..36]), "npm token");
    assert_found(
        &format!("-----BEGIN RSA {} KEY-----", "PRIVATE"),
        "private key",
    );
}

#[test]
fn finds_passwords_in_code_and_addresses() {
    let value = "q7Xw2".repeat(4);
    assert_found(&format!("const API_KEY = \"{value}\";"), "secret value");
    assert_found(&format!("  \"clientSecret\": \"{value}\","), "secret value");
    assert_found(&format!("db_password: '{value}'"), "secret value");
    assert_found(
        "url = postgres://admin:s3cretPass@db.company.net/app",
        "password in an address",
    );
}

#[test]
fn ignores_text_that_only_looks_like_a_secret() {
    for line in [
        "const apiKey = process.env.API_KEY;",
        "const API_KEY = \"your-api-key-goes-here-1234\";",
        "password: \"${DB_PASSWORD_FROM_VAULT_1}\"",
        "const passwordLabel = \"Enter your password 12345\";",
        "aws_key = AKIAIOSFODNN7EXAMPLE",
        "token = ghp_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        "postgres://user:password@localhost:5432/app",
        "postgres://user:s3cretPass@127.0.0.1/app",
        "postgres://${USER}:${PASS}@db.company.net/app",
        "https://example.com/a:b@c",
        ".sk-fading-circle-container-with-a-very-long-name {",
        "-----BEGIN PUBLIC KEY-----",
        "line.contains(\"-----BEGIN \") && line.contains(\"PRIVATE KEY\")",
        "const tokenizer = \"cl100kBaseEncodingModel\";",
        "සිංහල පෙළ: \"මුරපදය\"",
    ] {
        assert_clean(line);
    }
}

#[test]
fn finds_files_that_hold_secrets() {
    for (path, kind) in [
        (".env", "settings file with secrets"),
        ("backend/.env.local", "settings file with secrets"),
        (".env.production", "settings file with secrets"),
        ("deploy/id_ed25519", "private key"),
        ("certs/server.pfx", "private key"),
    ] {
        assert_eq!(kinds(path, "A=1"), [kind], "path: {path}");
    }
    for path in [".env.example", ".env.sample", "id_ed25519.pub", "env.ts"] {
        assert_eq!(kinds(path, "A=1"), [""; 0], "path: {path}");
    }
}

#[test]
fn says_where_the_secret_is() {
    let change = Change {
        patch: format!(
            "@@ -3,0 +4 @@ fn a\n+ok\n@@ -9,2 +11,2 @@\n-old\n-old\n+ok\n+{}\n",
            github_token()
        ),
        ..Change::new(ChangeKind::Modified, "src/a.rs")
    };
    let found = find_secrets(&[change]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "src/a.rs");
    assert_eq!(found[0].line, Some(12));
}

#[test]
fn taking_a_secret_out_is_fine() {
    let removed_line = Change {
        patch: format!("@@ -1 +0,0 @@\n-{}\n", github_token()),
        ..Change::new(ChangeKind::Modified, "src/a.rs")
    };
    let changes = [
        removed_line,
        Change::new(ChangeKind::Deleted, ".env"),
        Change::new(ChangeKind::Deleted, "id_rsa"),
    ];
    assert!(find_secrets(&changes).is_empty());
}

#[test]
fn made_up_passwords_in_tests_are_fine() {
    let line = format!("password = \"{}\"", "q7Xw2".repeat(4));
    assert_eq!(kinds("tests/login.py", &line), [""; 0]);
    assert_eq!(kinds("tests/login.py", &github_token()), ["GitHub token"]);
    assert_eq!(kinds("package-lock.json", &line), [""; 0]);
}

#[test]
fn the_program_warns_but_never_prints_the_secret() {
    let repo = empty_repo("secrets");
    write(
        &repo,
        "src/api.ts",
        &format!("\nconst t = '{}';\n", github_token()),
    );
    write(&repo, ".env", "DB=1\n");
    git(&repo, &["add", "."]);

    let output = commit_roast(&repo, &["generate"]);
    let message = String::from_utf8(output.stdout).unwrap();
    let warning = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success());
    assert!(!message.contains("secret"), "{message}");
    assert!(
        warning.contains("- .env: settings file with secrets"),
        "{warning}"
    );
    assert!(
        warning.contains("- src/api.ts:2: GitHub token"),
        "{warning}"
    );

    let json: Value = serde_json::from_str(&stdout(&repo, &["generate", "--json"])).unwrap();
    assert_eq!(json["secrets"].as_array().map(Vec::len), Some(2));
    assert_eq!(json["secrets"][1]["line"], 2);

    git(&repo, &["config", "commit.gpgsign", "false"]);
    write(&repo, ".git/MESSAGE", "feat: add api");
    let hook = stdout(&repo, &["hook", ".git/MESSAGE"]);
    assert!(hook.contains("src/api.ts:2: GitHub token"), "{hook}");
    assert!(hook.contains("git reset --soft HEAD~1"), "{hook}");

    for text in [message, warning, json.to_string(), hook] {
        assert!(!text.contains(&github_token()), "{text}");
    }
}
