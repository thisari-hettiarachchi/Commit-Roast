//! Finds the functions, classes and similar that a patch adds or removes.
//!
//! This looks at single lines instead of parsing each language, so it only
//! accepts lines that clearly are definitions.

use crate::files::{Change, ChangeKind, extension, is_test};
use crate::lists::lists_for_subject;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Symbol {
    pub name: String,
    pub is_public: bool,
    /// The whole line, to recognise a rename.
    pub line: String,
}

const SCRIPT_EXTENSIONS: &[&str] = &["js", "jsx", "mjs", "cjs", "svelte", "ts", "tsx", "vue"];

const OTHER_EXTENSIONS: &[&str] = &[
    "cs", "dart", "go", "java", "kt", "php", "py", "rb", "rs", "swift",
];

const PUBLIC_MODIFIERS: &[&str] = &["export", "pub", "public"];

const OTHER_MODIFIERS: &[&str] = &[
    "abstract",
    "async",
    "const",
    "data",
    "declare",
    "default",
    "final",
    "internal",
    "open",
    "override",
    "partial",
    "private",
    "protected",
    "sealed",
    "static",
    "suspend",
    "unsafe",
];

const KEYWORDS: &[&str] = &[
    "class",
    "def",
    "enum",
    "fn",
    "fun",
    "func",
    "function",
    "function*",
    "interface",
    "struct",
    "trait",
    "type",
];

/// Names that say nothing about the change.
const GENERIC_NAMES: &[&str] = &["constructor", "default", "main", "new", "setup", "tests"];

/// Describes the code that changed, such as "add validate_password".
///
/// Returns the most detailed text first, so a shorter one can be used if it is
/// too long. Returns nothing if no definition was added, removed or renamed, or if whole
/// files were, because then the file names say more.
pub(crate) fn describe_symbols(changes: &[Change]) -> Vec<String> {
    let only_tests = changes.iter().all(|change| is_test(&change.path));
    let mut added = Vec::new();
    let mut removed = Vec::new();

    for change in changes {
        let extension = extension(&change.path);
        if !is_code(extension) || (is_test(&change.path) && !only_tests) {
            continue;
        }
        if change.kind != ChangeKind::Modified {
            return Vec::new();
        }
        collect(&change.patch, '+', extension, only_tests, &mut added);
        collect(&change.patch, '-', extension, only_tests, &mut removed);
    }

    // A name on both sides was edited or moved, not added or removed.
    let on_both_sides: Vec<String> = added
        .iter()
        .filter(|new| removed.iter().any(|old| old.name == new.name))
        .map(|symbol| symbol.name.clone())
        .collect();
    added.retain(|symbol| !on_both_sides.contains(&symbol.name));
    removed.retain(|symbol| !on_both_sides.contains(&symbol.name));

    match (added.as_slice(), removed.as_slice()) {
        ([], []) => Vec::new(),
        (_, []) => list("add", added),
        ([], _) => list("remove", removed),
        ([new], [old]) if is_rename(old, new) => {
            vec![format!("rename {} to {}", old.name, new.name)]
        }
        // Code was replaced, so only what others can use is worth a subject.
        _ => {
            added.retain(|symbol| symbol.is_public);
            list("add", added)
        }
    }
}

/// True if only the name differs between two definitions.
///
/// Without parameters any two definitions look the same, so that proves nothing.
pub(crate) fn is_rename(old: &Symbol, new: &Symbol) -> bool {
    let has_parameters = old.line.contains('(') && !old.line.contains("()");
    has_parameters && old.name != new.name && old.line.replacen(&old.name, &new.name, 1) == new.line
}

pub(crate) fn is_code(extension: &str) -> bool {
    SCRIPT_EXTENSIONS.contains(&extension) || OTHER_EXTENSIONS.contains(&extension)
}

/// Adds the definitions on the lines of a patch that start with `side`.
pub(crate) fn collect(
    patch: &str,
    side: char,
    extension: &str,
    with_tests: bool,
    found: &mut Vec<Symbol>,
) {
    let mut previous = "";
    for line in patch.lines().filter_map(|line| line.strip_prefix(side)) {
        let is_test = previous.starts_with("#[test") || previous.starts_with("#[tokio::test");
        if let Some(symbol) = definition(line, extension) {
            let is_new = found.iter().all(|other| other.name != symbol.name);
            if is_new && (with_tests || !is_test) {
                found.push(symbol);
            }
        }
        previous = line.trim();
    }
}

/// Names public symbols first, because they matter more to a reader.
fn list(verb: &str, mut symbols: Vec<Symbol>) -> Vec<String> {
    symbols.sort_by_key(|symbol| !symbol.is_public);
    let names: Vec<_> = symbols.into_iter().map(|symbol| symbol.name).collect();
    lists_for_subject(&names, "more")
        .into_iter()
        .map(|names| format!("{verb} {names}"))
        .collect()
}

/// Returns the functions and classes that hold the edited lines of a patch.
///
/// Git writes the last unindented line above each edit after the `@@`. The edit
/// is inside that definition only if all of its lines are indented.
pub(crate) fn surrounding(patch: &str, extension: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut lines = patch.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(header) = line.strip_prefix("@@ ") else {
            continue;
        };
        let mut is_inside = true;
        while let Some(edit) = lines.next_if(|line| !line.starts_with("@@ ")) {
            let edit = edit.get(1..).unwrap_or_default();
            let is_blank = edit.trim().is_empty();
            is_inside &= is_blank || edit.starts_with(char::is_whitespace);
            // New code inside a class is named by itself.
            is_inside &= definition(edit, extension).is_none();
        }

        let name = header
            .split_once(" @@ ")
            .filter(|_| is_inside)
            .and_then(|(_, above)| {
                definition(above, extension)
                    .map(|symbol| symbol.name)
                    .or_else(|| implemented_type(above, extension))
                    .or_else(|| constant(above, extension))
            });
        found.extend(name.filter(|name| !found.contains(name)));
    }
    found
}

/// Returns `Cli` for the Rust lines `impl Cli {` and `impl Display for Cli {`.
fn implemented_type(line: &str, extension: &str) -> Option<String> {
    let rest = line.strip_prefix("impl").filter(|_| extension == "rs")?;
    let rest = rest.strip_suffix('{')?.trim();
    let name = rest.rsplit(" for ").next()?;
    name.chars()
        .all(|c| c.is_alphanumeric() || c == '_')
        .then(|| name.to_string())
}

/// Returns `ROLES` for the line `export const ROLES: Roles = {`.
fn constant(line: &str, extension: &str) -> Option<String> {
    let line = Some(line).filter(|_| SCRIPT_EXTENSIONS.contains(&extension))?;
    let rest = line.strip_prefix("export ").unwrap_or(line);
    let rest = rest.strip_prefix("const ")?;
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))?;
    let is_group = rest.ends_with(['{', '[']);
    (is_group && end > 1).then(|| rest[..end].to_string())
}

/// Reads a line such as `pub fn login(` or `export class Session {`.
fn definition(line: &str, extension: &str) -> Option<Symbol> {
    let is_indented = line.starts_with(char::is_whitespace);
    let is_script = SCRIPT_EXTENSIONS.contains(&extension);
    let line = line.trim();
    let mut is_public = false;
    let mut rest = line;

    let after_keyword = loop {
        let (word, tail) = rest.split_once(char::is_whitespace)?;
        let tail = tail.trim_start();
        if is_script && matches!(word, "const" | "let" | "var") {
            // Only functions at the top level, not every variable.
            let is_function = tail.contains("=>") || tail.contains("= function");
            if is_indented || !is_function {
                return None;
            }
            break tail;
        }
        if KEYWORDS.contains(&word) {
            break tail;
        }
        if PUBLIC_MODIFIERS.contains(&word) || word.starts_with("pub(") {
            is_public = true;
        } else if !OTHER_MODIFIERS.contains(&word) {
            return None;
        }
        rest = tail;
    };

    // Go methods have a receiver before the name: `func (s *Server) Start(`.
    let after_keyword = match after_keyword.strip_prefix('(') {
        Some(receiver) if extension == "go" => receiver.split_once(')')?.1.trim_start(),
        _ => after_keyword,
    };
    let end = after_keyword
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(after_keyword.len());
    let (name, after_name) = after_keyword.split_at(end);

    let looks_like_a_name = name.len() > 1
        && !name.starts_with(|c: char| c.is_numeric())
        && !name.starts_with("__")
        && !GENERIC_NAMES.contains(&name);
    // Rejects prose such as "class of things that work".
    let looks_like_code =
        after_name.is_empty() || line.ends_with(['{', '}', '(', ')', ':', ';', ',', '=', '>']);

    (looks_like_a_name && looks_like_code).then(|| Symbol {
        name: name.to_string(),
        is_public: is_public || (extension == "go" && name.starts_with(|c: char| c.is_uppercase())),
        line: line.to_string(),
    })
}
