/// Joins names for a sentence: "a", "a and b" or "a, b and c".
fn join(names: &[impl AsRef<str>]) -> String {
    let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    match names.as_slice() {
        [] => String::new(),
        [only] => only.to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// Joins names, and counts the ones after `max`: "a, b and 3 more".
pub(crate) fn list(names: &[impl AsRef<str>], max: usize, rest: &str) -> String {
    if names.len() <= max {
        return join(names);
    }
    let shown: Vec<&str> = names[..max].iter().map(AsRef::as_ref).collect();
    format!("{} and {} {rest}", shown.join(", "), names.len() - max)
}

/// Returns lists for a subject, from the most detailed to the shortest.
pub(crate) fn lists_for_subject(names: &[impl AsRef<str>], rest: &str) -> Vec<String> {
    match names.len() {
        0 => Vec::new(),
        1 => vec![join(names)],
        2 | 3 => vec![join(names), list(names, 1, rest)],
        _ => vec![list(names, 2, rest), list(names, 1, rest)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_and_counts_names() {
        assert_eq!(list(&["a"], 3, "more"), "a");
        assert_eq!(list(&["a", "b"], 3, "more"), "a and b");
        assert_eq!(list(&["a", "b", "c"], 3, "more"), "a, b and c");
        assert_eq!(list(&["a", "b", "c", "d"], 3, "more"), "a, b, c and 1 more");
    }
}
