//! Writes the list below the subject: what changed in each file.
//!
//! Everything here is read from the patch. Settings are named without their
//! values, because those can be secret.

use std::fmt::Display;

use crate::files::{
    Change, ChangeKind, extension, file_name, is_lock_file, is_test, main_changes, migration_name,
};
use crate::hints::Hints;
use crate::lists::list;
use crate::notes::{notes, notes_in};
use crate::suggest::suggest_with;
use crate::symbols::{Symbol, collect, is_code, is_rename, surrounding};

const MAX_FILES: usize = 10;
const MAX_NAMES: usize = 3;
/// Long names, such as those of tests, fill a line quickly.
const MAX_NAME_CHARS: usize = 50;

/// Keys that every workflow or manifest repeats, so naming them says nothing.
const GENERIC_KEYS: &[&str] = &[
    "env", "id", "if", "key", "name", "on", "run", "steps", "type", "uses", "value", "with",
];

/// Writes a whole message: a subject, the reason, and a list of what changed.
///
/// New comments that explain the code stand in for the names in their files.
///
/// Returns `None` if there is nothing useful to say.
pub fn generate(changes: &[Change], hints: &Hints) -> Option<String> {
    let subject = suggest_with("", changes, hints)?;
    let mut message = subject.clone();
    if let Some(reason) = hints.reason_line() {
        message.push_str(&format!("\n\n{reason}"));
    }

    let main = main_changes(changes);
    let is_main = |change: &Change| main.iter().any(|other| std::ptr::eq(*other, change));
    let others = changes
        .iter()
        .filter(|change| !is_main(change) && !is_lock_file(&change.path));
    let files: Vec<&Change> = main.iter().copied().chain(others).collect();

    let notes = notes(&files);
    // A comment that is already the subject would only repeat it.
    let is_subject = |note: &str| {
        let end = format!(": {}", note.to_lowercase());
        subject.to_lowercase().ends_with(&end)
    };
    let explained: Vec<&String> = notes.iter().filter(|note| !is_subject(note)).collect();
    let files: Vec<&Change> = files
        .into_iter()
        // A migration has to be run, so it is always listed.
        .filter(|change| migration_name(&change.path).is_some() || notes_in(change).is_empty())
        .collect();
    if explained.is_empty() && files.is_empty() {
        return Some(message);
    }

    if let ([], [only]) = (notes.as_slice(), files.as_slice()) {
        let named = named_changes(only).describe();
        let is_repeat = named.is_none_or(|named| subject.ends_with(&format!(": {named}")));
        if is_repeat && only.kind != ChangeKind::Renamed {
            return Some(message);
        }
    }

    message.push('\n');
    for note in explained {
        message.push_str(&format!("\n- {note}"));
    }
    for change in files.iter().take(MAX_FILES) {
        let name = file_name(&change.path);
        let is_repeated = files
            .iter()
            .filter(|other| file_name(&other.path) == name)
            .count()
            > 1;
        let label = if is_repeated { &change.path } else { name };
        message.push_str(&format!("\n- {}", describe(change, label)));
    }
    match files.len().saturating_sub(MAX_FILES) {
        0 => {}
        1 => message.push_str("\n- Change 1 other file"),
        rest => message.push_str(&format!("\n- Change {rest} other files")),
    }
    Some(message)
}

/// Lists as many names as fit, but at least one.
fn short_list(names: &[String]) -> String {
    let mut chars = 0;
    let fitting = names
        .iter()
        .take(MAX_NAMES)
        .take_while(|name| {
            chars += name.chars().count();
            chars <= MAX_NAME_CHARS
        })
        .count();
    list(names, fitting.max(1), "more")
}

/// Describes one file, such as "Update login.ts: add verify, remove old".
fn describe(change: &Change, label: &str) -> String {
    let named = named_changes(change);
    match change.kind {
        ChangeKind::Deleted => format!("Remove {label}"),
        ChangeKind::Added if !named.added.is_empty() => {
            format!("Add {label}: {}", short_list(&named.added))
        }
        ChangeKind::Added => format!("Add {label}"),
        ChangeKind::Modified => with_names(format!("Update {label}"), &named),
        ChangeKind::Renamed => with_names(describe_rename(change, label), &named),
    }
}

fn with_names(start: String, named: &NamedChanges) -> String {
    match named.describe() {
        Some(names) => format!("{start}: {names}"),
        None => start,
    }
}

fn describe_rename(change: &Change, label: &str) -> String {
    let Some(old_path) = &change.old_path else {
        return format!("Rename {label}");
    };
    let old_name = file_name(old_path);
    let new_name = file_name(&change.path);
    if old_path.strip_suffix(old_name) == change.path.strip_suffix(new_name) {
        format!("Rename {old_name} to {new_name}")
    } else {
        format!("Move {old_path} to {}", change.path)
    }
}

#[derive(Default)]
struct NamedChanges {
    added: Vec<String>,
    removed: Vec<String>,
    changed: Vec<String>,
    renamed: Option<(String, String)>,
}

impl NamedChanges {
    /// Returns text such as "add verify, change check", or `None` if empty.
    fn describe(&self) -> Option<String> {
        if let Some((old, new)) = &self.renamed {
            return Some(format!("rename {old} to {new}"));
        }
        let parts: Vec<String> = [
            ("add", &self.added),
            ("remove", &self.removed),
            ("change", &self.changed),
        ]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(verb, names)| format!("{verb} {}", short_list(names)))
        .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

/// Finds the functions, settings, sections or styles that a patch touches.
fn named_changes(change: &Change) -> NamedChanges {
    // A new settings file is mostly standard keys, so its name is enough.
    let is_new = change.kind == ChangeKind::Added;
    let Some(format) = Format::of(&change.path).filter(|f| !(is_new && f.is_settings())) else {
        return NamedChanges::default();
    };

    let with_tests = is_test(&change.path);
    let added = format.names(&change.patch, '+', with_tests);
    let removed = format.names(&change.patch, '-', with_tests);
    if let ([new], [old]) = (added.as_slice(), removed.as_slice()) {
        if matches!(format, Format::Code(_)) && is_rename(old, new) {
            return NamedChanges {
                renamed: Some((format.show(&old.name), format.show(&new.name))),
                ..NamedChanges::default()
            };
        }
    }

    let mut found = NamedChanges::default();
    for symbol in &added {
        match removed.iter().find(|old| old.name == symbol.name) {
            None => found.added.push(format.show(&symbol.name)),
            Some(old) if !is_same_line(&old.line, &symbol.line) => {
                found.changed.push(format.show(&symbol.name));
            }
            Some(_) => {}
        }
    }
    for symbol in &removed {
        if added.iter().all(|new| new.name != symbol.name) {
            found.removed.push(format.show(&symbol.name));
        }
    }

    if let Format::Code(extension) = format {
        for name in surrounding(&change.patch, extension) {
            let is_known = [&found.added, &found.removed, &found.changed]
                .iter()
                .any(|names| names.contains(&name));
            if !is_known {
                found.changed.push(name);
            }
        }
    }
    found
}

/// A new line below a JSON entry adds a comma to it, which is not a change.
fn is_same_line(a: &str, b: &str) -> bool {
    a.trim_end_matches(',') == b.trim_end_matches(',')
}

/// How to find names in a file.
#[derive(Clone, Copy)]
enum Format<'a> {
    Code(&'a str),
    Markdown,
    Styles,
    Json,
    Yaml,
    /// Lines such as `key = value`.
    Pairs,
}

impl<'a> Format<'a> {
    fn of(path: &'a str) -> Option<Self> {
        if is_lock_file(path) {
            return None;
        }
        match extension(path) {
            code if is_code(code) => Some(Self::Code(code)),
            "md" | "mdx" => Some(Self::Markdown),
            "css" | "scss" | "less" => Some(Self::Styles),
            "json" | "jsonc" => Some(Self::Json),
            "yml" | "yaml" => Some(Self::Yaml),
            "toml" | "ini" | "properties" | "env" => Some(Self::Pairs),
            _ if file_name(path).starts_with(".env") => Some(Self::Pairs),
            _ => None,
        }
    }

    fn is_settings(self) -> bool {
        matches!(self, Self::Json | Self::Yaml | Self::Pairs)
    }

    fn show(self, name: &str) -> String {
        match self {
            Self::Markdown => format!("\"{name}\" section"),
            _ => name.to_string(),
        }
    }

    /// Returns the names on one side of a patch, each only once.
    fn names(self, patch: &str, side: char, with_tests: bool) -> Vec<Symbol> {
        let mut found: Vec<Symbol> = Vec::new();
        if let Self::Code(extension) = self {
            collect(patch, side, extension, with_tests, &mut found);
            // Readers care most about what other code can use.
            found.sort_by_key(|symbol| !symbol.is_public);
            return found;
        }

        let mut in_code_block = false;
        for line in patch.lines().filter_map(|line| line.strip_prefix(side)) {
            if line.trim_start().starts_with("```") {
                in_code_block = !in_code_block;
            }
            if matches!(self, Self::Markdown) && in_code_block {
                continue;
            }
            let symbol = self
                .name_on(line.trim())
                .map(|name| Symbol::new(name, line.trim()));
            found.extend(symbol.filter(|new| found.iter().all(|old| old.name != new.name)));
        }
        found
    }

    fn name_on(self, line: &str) -> Option<&str> {
        let is_key = |key: &str| {
            !key.is_empty()
                && !GENERIC_KEYS.contains(&key)
                && key
                    .chars()
                    .all(|c| c.is_alphanumeric() || "_-./@".contains(c))
        };
        match self {
            Self::Code(_) => None,
            Self::Markdown => {
                let level = line.chars().take_while(|&c| c == '#').count();
                let title = line[level..].strip_prefix(' ')?;
                let title = title.trim_end_matches('#').trim();
                ((2..=4).contains(&level) && !title.is_empty()).then_some(title)
            }
            Self::Styles => {
                let selector = line.strip_suffix('{')?.trim();
                let is_plain =
                    selector.starts_with(|c: char| c.is_alphabetic() || ".#:".contains(c));
                let is_keyframe = matches!(selector, "from" | "to");
                (is_plain && !is_keyframe && selector.len() <= 40).then_some(selector)
            }
            Self::Json => {
                let (key, rest) = line.strip_prefix('"')?.split_once('"')?;
                (rest.trim_start().starts_with(':') && is_key(key)).then_some(key)
            }
            Self::Yaml => {
                let line = line.strip_prefix("- ").unwrap_or(line);
                let (key, value) = line.split_once(':')?;
                let key = key.trim_matches(['"', '\'']);
                ((value.is_empty() || value.starts_with(' ')) && is_key(key)).then_some(key)
            }
            Self::Pairs => {
                let (key, _) = line.split_once('=')?;
                let key = key.trim().trim_matches('"');
                is_key(key).then_some(key)
            }
        }
    }
}

impl Symbol {
    fn new(name: impl Display, line: &str) -> Self {
        Self {
            name: name.to_string(),
            is_public: false,
            line: line.to_string(),
        }
    }
}
