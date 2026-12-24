//! Finds the functions, classes and similar that a patch adds or removes.
//!
//! This looks at single lines instead of parsing each language, so it only
//! accepts lines that clearly are definitions.

use crate::files::{Change, ChangeKind, extension, is_test};

#[derive(Clone, PartialEq, Eq)]
struct Symbol {
    name: String,
    is_public: bool,
    /// The whole line, to recognise a rename.
    line: String,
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
/// Returns `None` if no definition was added, removed or renamed, or if whole
/// files were, because then the file names say more.
pub(crate) fn describe_symbols(changes: &[Change]) -> Option<String> {
    let only_tests = changes.iter().all(|change| is_test(&change.path));
    let mut added = Vec::new();
    let mut removed = Vec::new();

    for change in changes {
        let extension = extension(&change.path);
        let is_code =
            SCRIPT_EXTENSIONS.contains(&extension) || OTHER_EXTENSIONS.contains(&extension);
        if !is_code || (is_test(&change.path) && !only_tests) {
            continue;
        }
        if change.kind != ChangeKind::Modified {
            return None;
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
        ([], []) => None,
        (_, []) => Some(format!("add {}", list(added))),
        ([], _) => Some(format!("remove {}", list(removed))),
        ([new], [old]) if old.line.replacen(&old.name, &new.name, 1) == new.line => {
            Some(format!("rename {} to {}", old.name, new.name))
        }
        _ => None,
    }
}

/// Adds the definitions on the lines of a patch that start with `side`.
fn collect(patch: &str, side: char, extension: &str, with_tests: bool, found: &mut Vec<Symbol>) {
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
fn list(mut symbols: Vec<Symbol>) -> String {
    symbols.sort_by_key(|symbol| !symbol.is_public);
    match symbols.as_slice() {
        [first, second] => format!("{} and {}", first.name, second.name),
        [first, _, _, ..] => format!("{} and {} more", first.name, symbols.len() - 1),
        _ => symbols.remove(0).name,
    }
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
