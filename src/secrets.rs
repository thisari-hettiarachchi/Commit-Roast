//! Finds keys and passwords that should not be committed.
//!
//! This only knows common formats, so it can miss a secret. It never returns
//! the secret itself, so nothing can print it by accident.

use crate::files::{Change, ChangeKind, extension, file_name, is_lock_file, is_test};

/// A place that seems to hold a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Secret {
    pub path: String,
    /// Missing if the whole file is the problem.
    pub line: Option<usize>,
    pub kind: &'static str,
}

/// How a key of a known service starts, and how many characters follow.
const KNOWN_KEYS: &[(&str, usize, &str)] = &[
    ("AKIA", 16, "AWS access key"),
    ("ASIA", 16, "AWS access key"),
    ("AIza", 35, "Google API key"),
    ("ghp_", 36, "GitHub token"),
    ("gho_", 36, "GitHub token"),
    ("ghu_", 36, "GitHub token"),
    ("ghs_", 36, "GitHub token"),
    ("ghr_", 36, "GitHub token"),
    ("github_pat_", 40, "GitHub token"),
    ("glpat-", 20, "GitLab token"),
    ("npm_", 36, "npm token"),
    ("rk_live_", 20, "Stripe key"),
    ("sk_live_", 20, "Stripe key"),
    ("sk-ant-", 32, "Anthropic API key"),
    ("sk-", 32, "OpenAI API key"),
    ("xoxa-", 20, "Slack token"),
    ("xoxb-", 20, "Slack token"),
    ("xoxp-", 20, "Slack token"),
];

/// Endings of names that hold a secret, in lower case and without `_` or `-`.
const SECRET_NAMES: &[&str] = &[
    "accesskey",
    "accesstoken",
    "apikey",
    "apitoken",
    "authtoken",
    "password",
    "passwd",
    "privatekey",
    "secret",
    "secretkey",
];

const PLACEHOLDERS: &[&str] = &[
    "change-me",
    "change_me",
    "changeme",
    "dummy",
    "example",
    "fake",
    "placeholder",
    "sample",
    "xxxx",
    "your",
];

/// Passwords that everyone uses on their own computer.
const COMMON_PASSWORDS: &[&str] = &["admin", "pass", "password", "postgres", "root", "secret"];

/// Finds secrets in the lines that a commit adds.
pub fn find_secrets(changes: &[Change]) -> Vec<Secret> {
    changes
        .iter()
        .filter(|change| change.kind != ChangeKind::Deleted && !is_lock_file(&change.path))
        .flat_map(|change| match secret_file(change) {
            Some(kind) => vec![Secret {
                path: change.path.clone(),
                line: None,
                kind,
            }],
            None => secret_lines(change),
        })
        .collect()
}

/// Recognises files that exist to hold secrets, such as `.env`.
fn secret_file(change: &Change) -> Option<&'static str> {
    // An edit that only takes lines out does not add a secret.
    if change.kind == ChangeKind::Modified
        && !change.patch.is_empty()
        && change.count_lines('+') == 0
    {
        return None;
    }

    let name = file_name(&change.path);
    let is_settings = matches!(name, ".env" | ".env.prod" | ".env.production")
        || (name.starts_with(".env.") && name.ends_with(".local"));
    let is_key = matches!(name, "id_rsa" | "id_dsa" | "id_ecdsa" | "id_ed25519")
        || matches!(extension(name), "jks" | "keystore" | "p12" | "pfx" | "ppk");
    if is_settings {
        Some("settings file with secrets")
    } else {
        is_key.then_some("private key")
    }
}

fn secret_lines(change: &Change) -> Vec<Secret> {
    let with_passwords = !is_test(&change.path);
    let mut found = Vec::new();
    let mut number = None;
    for line in change.patch.lines() {
        if line.starts_with("@@ ") {
            number = first_line(line);
        } else if let Some(text) = line.strip_prefix('+') {
            let kind = known_key(text).or_else(|| {
                // Tests often have made-up passwords.
                let kind = password_in_address(text).or_else(|| secret_value(text));
                kind.filter(|_| with_passwords)
            });
            found.extend(kind.map(|kind| Secret {
                path: change.path.clone(),
                line: number,
                kind,
            }));
            number = number.map(|number| number + 1);
        }
    }
    found
}

/// Reads 12 from `@@ -9,2 +12,3 @@`.
fn first_line(header: &str) -> Option<usize> {
    let added = header.split(' ').find_map(|part| part.strip_prefix('+'))?;
    added.split(',').next()?.parse().ok()
}

fn known_key(line: &str) -> Option<&'static str> {
    let header = line.split_once("-----BEGIN ").map(|(_, rest)| rest);
    if header
        .and_then(|rest| rest.split_once("-----"))
        .is_some_and(|(name, _)| name.contains("PRIVATE KEY"))
    {
        return Some("private key");
    }
    KNOWN_KEYS.iter().find_map(|&(start, length, kind)| {
        line.match_indices(start)
            .any(|(at, _)| {
                let is_start = !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                let rest = &line[at + start.len()..];
                let end = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                    .unwrap_or(rest.len());
                let key = &rest[..end];
                is_start && key.len() >= length && is_random(key)
            })
            .then_some(kind)
    })
}

/// Words have no digits or capitals inside them, but keys do.
fn is_random(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
        && text.contains(|c: char| c.is_ascii_uppercase())
        && !is_placeholder(text)
}

fn is_placeholder(text: &str) -> bool {
    let text = text.to_lowercase();
    PLACEHOLDERS.iter().any(|word| text.contains(word))
}

/// Finds addresses such as `postgres://user:password@host/`.
fn password_in_address(line: &str) -> Option<&'static str> {
    line.match_indices("://")
        .any(|(at, separator)| {
            let address = line[at + separator.len()..]
                .split(|c: char| c.is_whitespace() || "/?#\"'`".contains(c))
                .next()
                .unwrap_or_default();
            let Some((login, host)) = address.rsplit_once('@') else {
                return false;
            };
            let Some((user, password)) = login.split_once(':') else {
                return false;
            };
            // Names without a dot, such as "localhost" or "db", are local.
            let host = host.split(':').next().unwrap_or_default();
            let is_local = !host.contains('.') || host.starts_with("127.") || host == "0.0.0.0";
            let is_made_up = password.is_empty()
                || password == user
                || password.contains(['$', '{', '<', '%', '*'])
                || COMMON_PASSWORDS.contains(&password)
                || is_placeholder(password)
                || is_placeholder(host);
            !is_local && !is_made_up
        })
        .then_some("password in an address")
}

/// Finds a name such as `API_KEY` with a fixed text as its value.
fn secret_value(line: &str) -> Option<&'static str> {
    line.match_indices(['=', ':'])
        .any(|(at, separator)| {
            let before = &line[..at];
            // TypeScript has a type in between: `apiKey: string = "..."`.
            let before_type = before.rsplit_once(':').map(|(name, _)| name);
            let is_secret = has_secret_name(before)
                || (separator == "=" && before_type.is_some_and(has_secret_name));
            is_secret && quoted(&line[at + separator.len()..]).is_some_and(is_secret_text)
        })
        .then_some("secret value")
}

/// Looks at the last name in the text, such as `db_password` or `"apiKey"`.
fn has_secret_name(text: &str) -> bool {
    let text = text.trim_end().trim_end_matches(['"', '\'', '`', ']']);
    let name: String = text
        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    SECRET_NAMES.iter().any(|ending| name.ends_with(ending))
}

/// Returns the text between quotes, if the value starts with one.
fn quoted(value: &str) -> Option<&str> {
    let value = value.trim_start();
    let quote = value.chars().next().filter(|c| "\"'`".contains(*c))?;
    value[1..].split_once(quote).map(|(text, _)| text)
}

fn is_secret_text(text: &str) -> bool {
    text.len() >= 16
        && text.chars().all(|c| c.is_ascii_graphic())
        && !text.contains(['$', '{', '<'])
        && !text.contains("://")
        && !text.starts_with('/')
        && text.contains(|c: char| c.is_ascii_digit())
        && text.contains(|c: char| c.is_ascii_alphabetic())
        && !is_placeholder(text)
}
