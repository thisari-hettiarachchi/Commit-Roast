/// The Conventional Commits types that count as a type.
const TYPES: &[&str] = &[
    "build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert", "style", "test",
];

/// Returns the first line with text, without surrounding whitespace.
pub fn subject(message: &str) -> &str {
    message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// Splits `type(scope)!: description` and returns the description.
///
/// Returns `None` if the subject does not start with a known type.
pub(crate) fn description_after_type(subject: &str) -> Option<&str> {
    let (prefix, description) = subject.split_once(':')?;
    let prefix = prefix.strip_suffix('!').unwrap_or(prefix);
    let kind = match prefix.split_once('(') {
        Some((kind, scope)) if scope.len() > 1 && scope.ends_with(')') => kind,
        Some(_) => return None,
        None => prefix,
    };

    TYPES
        .iter()
        .any(|known| known.eq_ignore_ascii_case(kind))
        .then(|| description.trim())
}
