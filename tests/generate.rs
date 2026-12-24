mod common;

use common::{empty_folder, empty_repo, error, git, stdout, write};
use serde_json::{Value, json};

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}: {text}"))
}

#[test]
fn prints_only_the_message() {
    let repo = empty_repo("generate");
    write(&repo, "src/auth/login.rs", "fn main() {}\n");
    write(&repo, "src/auth/it's ස.rs", "");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "feat: start project"]);
    write(&repo, "src/auth/it's ස.rs", "x\n");
    write(
        &repo,
        "src/auth/login.rs",
        "fn main() {}\npub fn check_password() {}\n",
    );
    git(&repo, &["add", "."]);

    // Paths and patches must not depend on the folder or on Git settings.
    git(&repo, &["config", "diff.noprefix", "true"]);
    git(&repo, &["config", "color.ui", "always"]);
    let text = stdout(&repo.join("src"), &["generate"]);
    assert!(
        text.starts_with("feat(auth): add check_password\n\n- ")
            && text.contains("\n- Update login.rs: add check_password\n"),
        "{text}"
    );

    git(&repo, &["commit", "-m", "wip"]);
    let last = stdout(&repo, &["last"]);
    assert!(
        last.contains("Try: feat(auth): add check_password"),
        "{last}"
    );
}

#[test]
fn explains_when_it_cannot_generate() {
    assert!(error(&empty_repo("generate-empty"), &["generate"]).contains("git add"));
    let no_repo = error(&empty_folder("generate-no-repo"), &["generate"]);
    assert!(no_repo.contains("not inside a Git repository"), "{no_repo}");
}

#[test]
fn generate_has_json_output() {
    let repo = empty_repo("generate-json");
    assert_eq!(
        json_of(&stdout(&repo, &["generate", "--json"])),
        json!({ "message": null, "files": [], "secrets": [], "parts": [] })
    );

    write(&repo, "src/auth/login.rs", "");
    git(&repo, &["add", "."]);
    assert_eq!(
        json_of(&stdout(&repo, &["generate", "--json"])),
        json!({
            "message": "feat(auth): add login",
            "files": [{ "path": "src/auth/login.rs", "change": "added" }],
            "secrets": [],
            "parts": [],
        })
    );
}

#[test]
fn roasts_have_json_output() {
    let folder = empty_folder("roast-json");

    let bad = json_of(&stdout(&folder, &["--json", "--", "added login"]));
    assert_eq!(bad["score"], 6);
    assert_eq!(bad["problems"].as_array().map(Vec::len), Some(2));
    assert_eq!(bad["suggestion"], "feat: add login");
    assert!(bad["roast"].is_string());

    let generated = json_of(&stdout(&folder, &["--json", "Merge branch 'main'"]));
    assert_eq!(generated["score"], Value::Null);
}

#[test]
fn text_after_two_dashes_is_always_a_message() {
    let folder = empty_folder("dashes");

    for message in ["last", "--spice", "-x"] {
        let text = stdout(&folder, &["--", message]);
        assert!(text.contains(&format!("\"{message}\".")), "{text}");
    }
}
