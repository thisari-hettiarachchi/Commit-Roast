/// The Conventional Commits types that count as a type.
const TYPES: &[&str] = &[
    "build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert", "style", "test",
];

/// A subject that starts with a known type, such as `fix(auth)!: handle errors`.
pub(crate) struct Typed<'a> {
    /// Everything before the colon, such as `fix(auth)!`.
    pub prefix: &'a str,
    pub description: &'a str,
}

/// Returns the first line with text, without surrounding whitespace.
pub fn subject(message: &str) -> &str {
    message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// Splits a subject at its type. Returns `None` if it has no known type.
pub(crate) fn split_type(subject: &str) -> Option<Typed<'_>> {
    let (prefix, description) = subject.split_once(':')?;
    let kind = prefix.strip_suffix('!').unwrap_or(prefix);
    let kind = match kind.split_once('(') {
        Some((kind, scope)) if scope.len() > 1 && scope.ends_with(')') => kind,
        Some(_) => return None,
        None => kind,
    };

    TYPES
        .iter()
        .any(|known| known.eq_ignore_ascii_case(kind))
        .then(|| Typed {
            prefix,
            description: description.trim(),
        })
}

/// Lowercase words without the punctuation around them.
pub(crate) fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
}
