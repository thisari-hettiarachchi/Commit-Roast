//! Finds new comments that explain a change.
//!
//! A comment is the only place in a patch where the author says why. Only plain
//! sentences are used, so code and settings in comments never reach a message.

use crate::files::{Change, ChangeKind, extension, is_test, migration_name};
use crate::hints::sounds_like_a_fix;
use crate::message::words;
use crate::secrets::find_secrets;
use crate::symbols::is_code;
use crate::verbs::is_imperative;

const MAX_NOTES: usize = 5;
const MIN_WORDS: usize = 4;
const MAX_CHARS: usize = 160;

/// Comments for tools, lawyers or later, instead of about the change.
const OTHER_PURPOSES: &[&str] = &["copyright", "fixme", "hack", "licensed", "todo", "xxx"];

/// Verbs that say how a program behaves. Verbs such as "add" and "return" are
/// left out, because comments use them for a single step.
const BEHAVIOR_VERBS: &[&str] = &[
    "allow", "avoid", "ensure", "fail", "hide", "ignore", "keep", "limit", "prevent", "refuse",
    "reject", "require", "retry", "skip", "stop", "validate", "wait",
];

/// Words that point at the code around a comment, which a subject does not have.
const POINTING_WORDS: &[&str] = &[
    "above", "below", "here", "it", "sync", "them", "these", "they", "this", "those",
];

/// Where a sentence goes on with the reason.
const REASON_STARTS: &[&str] = &[
    ", so ",
    " so that ",
    ", because ",
    " because ",
    ", otherwise ",
];

/// Phrases that take something away that was possible before.
const LIMITS: &[&str] = &[" but not ", " may not ", " must not ", " no longer "];

/// Returns the sentences that explain the code, with the most repeated first.
///
/// A migration comes before all, because it says what changes for the data.
pub(crate) fn notes(changes: &[&Change]) -> Vec<String> {
    let (migrations, code): (Vec<&Change>, Vec<&Change>) = changes
        .iter()
        .partition(|change| migration_name(&change.path).is_some());
    let mut first: Vec<String> = migrations.into_iter().flat_map(notes_in).collect();
    let mut found: Vec<(String, usize)> = Vec::new();
    for note in code.into_iter().flat_map(notes_in) {
        match found.iter_mut().find(|(other, _)| *other == note) {
            Some((_, count)) => *count += 1,
            None => found.push((note, 1)),
        }
    }
    found.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    first.extend(found.into_iter().map(|(note, _)| note));
    first.truncate(MAX_NOTES);
    first
}

/// Returns each new comment of an edited code file, without its period.
///
/// New files are left out, because they explain themselves and not a change.
pub(crate) fn notes_in(change: &Change) -> Vec<String> {
    if change.kind == ChangeKind::Added && migration_name(&change.path).is_some() {
        // The comment at the top is about all of it, and others are about a step.
        let has_header = change
            .patch
            .lines()
            .find(|line| line.starts_with('+'))
            .is_some_and(|line| line.starts_with("+--"));
        let header = comments(change, '+').into_iter().next();
        let note = header
            .filter(|_| has_header)
            .and_then(|text| sentence(&text));
        return note
            .filter(|note| !holds_secret(note))
            .into_iter()
            .collect();
    }
    let is_edit = matches!(change.kind, ChangeKind::Modified | ChangeKind::Renamed);
    if !is_edit || !is_code(extension(&change.path)) || is_test(&change.path) {
        return Vec::new();
    }
    // A comment on both sides was only moved.
    let old = comments(change, '-');
    let mut found: Vec<String> = Vec::new();
    for comment in comments(change, '+') {
        if old.contains(&comment) {
            continue;
        }
        if let Some(note) = sentence(&comment) {
            if !found.contains(&note) && !holds_secret(&note) {
                found.push(note);
            }
        }
    }
    found
}

/// Describes the change with a comment, such as "skip files without a name".
pub(crate) fn describe_notes(changes: &[&Change]) -> Vec<String> {
    notes(changes)
        .iter()
        .filter_map(|note| description(note))
        .collect()
}

/// Describes the change with the name of its migration, such as "add login attempts".
pub(crate) fn describe_migration(changes: &[Change]) -> Option<String> {
    let mut names = changes
        .iter()
        .filter(|change| change.kind == ChangeKind::Added)
        .filter_map(|change| Some((change, migration_name(&change.path)?)));
    let (migration, name) = names.next()?;
    if names.next().is_some() {
        return None;
    }

    // Tools also make up names such as "fat_captain_america".
    let others: String = changes
        .iter()
        .filter(|change| change.path != migration.path)
        .map(|change| format!("{}\n{}\n", change.path, change.patch).to_lowercase())
        .collect();
    let name = name.to_lowercase().replace(['_', '-'], " ");
    let words: Vec<&str> = name.split_whitespace().collect();
    let known = words.iter().filter(|word| others.contains(**word)).count();
    if words.len() < 2 || known * 2 < words.len() {
        return None;
    }

    match words.as_slice() {
        [first, ..] if is_imperative(first) => Some(words.join(" ")),
        [start @ .., last, "only"] if !start.is_empty() => {
            Some(format!("make {} {last}-only", start.join(" ")))
        }
        _ => Some(format!("add {}", words.join(" "))),
    }
}

/// True if a new comment says that something is not possible any more.
pub(crate) fn sets_a_limit(changes: &[&Change]) -> bool {
    notes(changes)
        .iter()
        .any(|note| LIMITS.iter().any(|limit| note.contains(limit)))
}

/// True if edited code handles more errors, or a new comment is about a failure.
pub(crate) fn handles_failure(changes: &[&Change]) -> bool {
    let count_errors = |side: char| -> usize {
        changes
            .iter()
            .filter(|change| is_code(extension(&change.path)) && !is_test(&change.path))
            .flat_map(|change| change.patch.lines())
            .filter_map(|line| line.strip_prefix(side))
            .filter(|line| {
                ["throw ", "raise "]
                    .iter()
                    .any(|word| line.trim().starts_with(word))
            })
            .count()
    };
    count_errors('+') > count_errors('-')
        || notes(changes).iter().any(|note| sounds_like_a_fix(note))
}

fn description(note: &str) -> Option<String> {
    let end = REASON_STARTS
        .iter()
        .filter_map(|start| note.find(start))
        .min()
        .unwrap_or(note.len());
    let text = &note[..end];
    let (verb, rest) = text.split_once(' ')?;
    let verb = verb.to_lowercase();
    let is_clear = BEHAVIOR_VERBS.contains(&verb.as_str())
        && words(rest).count() >= 2
        && !words(rest).any(|word| POINTING_WORDS.contains(&word.as_str()));
    is_clear.then(|| format!("{verb} {rest}"))
}

/// Joins comment lines that follow each other on one side of a patch.
fn comments(change: &Change, side: char) -> Vec<String> {
    let mark = match extension(&change.path) {
        "py" | "rb" => "#",
        "sql" => "--",
        _ => "//",
    };
    let mut found: Vec<String> = Vec::new();
    let mut is_open = false;
    for line in change.patch.lines() {
        // Text for documentation, such as `///`, describes code and not a change.
        let text = line
            .strip_prefix(side)
            .and_then(|line| line.trim().strip_prefix(mark))
            .filter(|text| text.is_empty() || text.starts_with(' '))
            .map(str::trim);
        match (text, found.last_mut()) {
            (Some(text), Some(last)) if is_open => {
                last.push(' ');
                last.push_str(text);
            }
            (Some(text), _) => found.push(text.to_string()),
            (None, _) => {}
        }
        is_open = text.is_some();
    }
    found
}

/// Returns the first sentence, or nothing if the comment is not plain text.
fn sentence(comment: &str) -> Option<String> {
    // A small letter after the period means an abbreviation, such as "e.g. this".
    let end = comment
        .match_indices(". ")
        .find(|(at, period)| !comment[at + period.len()..].starts_with(char::is_lowercase))
        .map_or(comment.len(), |(at, _)| at);
    let text = comment[..end].trim().trim_end_matches('.');
    // A reference such as "(docs/roles.md, section 6)" is for readers of the code.
    let text = match text.rsplit_once(" (") {
        Some((before, reference)) if reference.ends_with(')') && reference.contains('/') => before,
        _ => text,
    };
    let first = words(text).next()?;
    let is_plain = text.starts_with(char::is_uppercase)
        && !text.contains(['=', ':', ';', '{', '}', '<', '>', '`', '@'])
        && !OTHER_PURPOSES.contains(&first.as_str())
        && words(text).count() >= MIN_WORDS
        && text.chars().count() <= MAX_CHARS;
    is_plain.then(|| text.to_string())
}

fn holds_secret(note: &str) -> bool {
    let change = Change {
        patch: format!("+{note}\n"),
        ..Change::new(ChangeKind::Modified, "note")
    };
    !find_secrets(&[change]).is_empty()
}
