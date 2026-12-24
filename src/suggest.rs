use crate::files::{
    Change, ChangeKind, common_scope, common_type, display_name, is_lock_file, is_scope_name,
};
use crate::message::{split_type, subject, words};
use crate::rules::{check, is_shouting, is_too_short, is_vague};
use crate::verbs::{imperative_of, is_imperative};

/// Suggests a better subject, or `None` if there is nothing useful to say.
///
/// Keeps the user's words when they say something. Otherwise it describes the
/// changed files. A suggestion always passes every rule.
pub fn suggest(message: &str, changes: &[Change]) -> Option<String> {
    if check(message).is_empty() {
        return None;
    }

    let subject = subject(message);
    let typed = split_type(subject);
    let (label, text) = match &typed {
        Some(typed) => (None, typed.description),
        None => split_label(subject),
    };

    let says_nothing = is_vague(text) || is_too_short(text);
    let mut description = if says_nothing {
        describe(changes)?
    } else {
        tidy(text)
    };

    let prefix = match typed {
        Some(typed) => typed.prefix.to_string(),
        None => {
            let label_type = label.and_then(type_from_label);
            let kind = label_type
                .unwrap_or_else(|| guess_type(subject, &description, says_nothing, changes));
            if kind == "fix" {
                // "fix: fix crash" says the same thing twice.
                if let Some(rest) = description.strip_prefix("fix ") {
                    description = format!("resolve {rest}");
                }
            }

            let label_scope = label
                .filter(|label| label_type.is_none() && !is_vague(label))
                .map(str::to_lowercase);
            match label_scope.or_else(|| common_scope(changes)) {
                Some(scope) => format!("{kind}({scope})"),
                None => kind.to_string(),
            }
        }
    };

    let suggestion = format!("{prefix}: {description}");
    check(&suggestion).is_empty().then_some(suggestion)
}

/// Splits `login: add box` into its label and the rest.
fn split_label(subject: &str) -> (Option<&str>, &str) {
    match subject.split_once(": ") {
        Some((label, rest)) if is_scope_name(label) => (Some(label), rest.trim()),
        _ => (None, subject),
    }
}

/// Understands labels that people use in place of a real type.
fn type_from_label(label: &str) -> Option<&'static str> {
    match label.to_lowercase().as_str() {
        "bug" | "bugfix" | "fixed" | "fixes" | "hotfix" => Some("fix"),
        "doc" | "documentation" => Some("docs"),
        "feature" => Some("feat"),
        "tests" => Some("test"),
        _ => None,
    }
}

fn guess_type(
    subject: &str,
    description: &str,
    says_nothing: bool,
    changes: &[Change],
) -> &'static str {
    if let Some(kind) = common_type(changes) {
        return kind;
    }

    let words: Vec<String> = words(subject).collect();
    let mentions = |names: &[&str]| words.iter().any(|word| names.contains(&word.as_str()));

    // A vague "test" is more likely a throwaway message than a change to tests.
    if !says_nothing {
        if mentions(&["docs", "documentation", "readme"]) {
            return "docs";
        }
        if mentions(&["test", "tests"]) {
            return "test";
        }
    }
    if mentions(&["bug", "bugs", "fix", "fixed", "fixes", "fixing"]) {
        return "fix";
    }

    match description.split(' ').next() {
        Some("add" | "create" | "implement" | "introduce" | "support") => "feat",
        Some("clean" | "delete" | "drop" | "move" | "refactor" | "remove" | "rename") => "refactor",
        _ => "chore",
    }
}

/// Fixes the case, the first verb and the ending, and keeps the rest.
fn tidy(text: &str) -> String {
    let text = text.trim_end_matches('.').trim_end();
    let text = if is_shouting(text) {
        text.to_lowercase()
    } else {
        text.to_string()
    };

    let (first, rest) = text.split_once(' ').unwrap_or((&text, ""));
    let lowercase = first.to_lowercase();
    let verb = match imperative_of(&lowercase) {
        Some(verb) => verb,
        None if is_imperative(&lowercase) => &lowercase,
        None => return text,
    };
    format!("{verb} {rest}").trim_end().to_string()
}

/// Describes the changed files, such as "update login and session".
fn describe(changes: &[Change]) -> Option<String> {
    let has_other_files = changes.iter().any(|change| !is_lock_file(&change.path));
    let changes: Vec<&Change> = changes
        .iter()
        .filter(|change| !has_other_files || !is_lock_file(&change.path))
        .collect();

    let first = changes.first()?;
    let verb = if changes.iter().any(|change| change.kind != first.kind) {
        "update"
    } else {
        match first.kind {
            ChangeKind::Added => "add",
            ChangeKind::Modified => "update",
            ChangeKind::Deleted => "remove",
            ChangeKind::Renamed => "rename",
        }
    };

    let name = |change: &Change| display_name(&change.path, is_vague).to_string();
    let files = match changes.as_slice() {
        [only] => name(only),
        [a, b] if name(a) != name(b) => format!("{} and {}", name(a), name(b)),
        [a, _] => format!("{} and 1 other file", name(a)),
        [a, others @ ..] => format!("{} and {} other files", name(a), others.len()),
        [] => return None,
    };
    Some(format!("{verb} {files}"))
}
