use crate::files::{
    Change, ChangeKind, common_scope, common_type, display_name, file_name, is_scope_name,
    main_changes,
};
use crate::hints::Hints;
use crate::lists::{list, lists_for_subject};
use crate::message::{Typed, split_type, subject, words};
use crate::notes::{describe_migration, describe_notes, handles_failure, sets_a_limit};
use crate::rules::{check, is_shouting, is_too_short, is_vague};
use crate::symbols::describe_symbols;
use crate::verbs::{imperative_of, is_imperative};

/// Suggests a better subject, or `None` if there is nothing useful to say.
///
/// Keeps the user's words when they say something. Otherwise it describes the
/// code or files that changed. A suggestion always passes every rule.
pub fn suggest(message: &str, changes: &[Change]) -> Option<String> {
    suggest_with(message, changes, &Hints::default())
}

pub(crate) fn suggest_with(message: &str, changes: &[Change], hints: &Hints) -> Option<String> {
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
    let descriptions = if says_nothing {
        [
            describe_migration(changes).into_iter().collect(),
            describe_symbols(changes),
            describe_notes(&main_changes(changes)),
            describe_files(changes),
        ]
        .concat()
    } else {
        vec![tidy(text)]
    };

    descriptions
        .into_iter()
        .map(|description| {
            add_prefix(
                subject,
                typed.as_ref(),
                label,
                description,
                says_nothing,
                changes,
                hints,
            )
        })
        .find(|suggestion| check(suggestion).is_empty())
}

fn add_prefix(
    subject: &str,
    typed: Option<&Typed>,
    label: Option<&str>,
    mut description: String,
    says_nothing: bool,
    changes: &[Change],
    hints: &Hints,
) -> String {
    let prefix = match typed {
        Some(typed) => typed.prefix.to_string(),
        None => {
            let label_type = label.and_then(type_from_label);
            let kind = hints
                .kind
                .or(label_type)
                .or_else(|| common_type(&main_changes(changes)))
                .or_else(|| hints.guess_type())
                .unwrap_or_else(|| {
                    let guess = guess_type(subject, &description, says_nothing);
                    let is_unsure = guess == "chore" && says_nothing;
                    let all: Vec<&Change> = changes.iter().collect();
                    if is_unsure && (handles_failure(&main_changes(changes)) || sets_a_limit(&all))
                    {
                        "fix"
                    } else {
                        guess
                    }
                });
            if kind == "fix" {
                // "fix: fix crash" says the same thing twice.
                if let Some(rest) = description.strip_prefix("fix ") {
                    description = format!("resolve {rest}");
                }
            }

            let label_scope = label
                .filter(|label| label_type.is_none() && !is_vague(label))
                .map(str::to_lowercase);
            match label_scope.or_else(|| common_scope(&main_changes(changes))) {
                Some(scope) => format!("{kind}({scope})"),
                None => kind.to_string(),
            }
        }
    };

    format!("{prefix}: {description}")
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

fn guess_type(subject: &str, description: &str, says_nothing: bool) -> &'static str {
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

/// Describes the main files, such as "update login and session".
///
/// Returns the most detailed text first, like `describe_symbols`.
fn describe_files(changes: &[Change]) -> Vec<String> {
    let changes = main_changes(changes);
    let Some(first) = changes.first() else {
        return Vec::new();
    };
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

    // "setup" alone would be unclear next to setup.py and setup.cmd.
    let stem = |path: &str| {
        file_name(path)
            .split('.')
            .next()
            .unwrap_or_default()
            .to_string()
    };
    let mut names: Vec<&str> = Vec::new();
    for change in &changes {
        let is_unclear = changes
            .iter()
            .any(|other| other.path != change.path && stem(&other.path) == stem(&change.path));
        names.push(display_name(&change.path, |name| {
            is_unclear || is_vague(name)
        }));
    }

    let rest = if names.len() == 2 {
        "other file"
    } else {
        "other files"
    };
    let has_repeats = names
        .iter()
        .enumerate()
        .any(|(i, name)| names[..i].contains(name));
    let lists = if has_repeats {
        vec![list(&names, 1, rest)]
    } else {
        lists_for_subject(&names, rest)
    };
    lists
        .into_iter()
        .map(|files| format!("{verb} {files}"))
        .collect()
}
