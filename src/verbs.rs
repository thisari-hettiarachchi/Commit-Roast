/// Imperative verbs, each with the forms that should be replaced by it.
///
/// This is a list because endings alone would also catch words like "embed".
const VERBS: &[(&str, &[&str])] = &[
    ("add", &["added", "adding", "adds"]),
    ("change", &["changed", "changes", "changing"]),
    ("create", &["created", "creates", "creating"]),
    ("delete", &["deleted", "deletes", "deleting"]),
    ("drop", &["dropped", "dropping", "drops"]),
    ("fix", &["fixed", "fixes", "fixing"]),
    ("implement", &["implemented", "implementing", "implements"]),
    ("improve", &["improved", "improves", "improving"]),
    ("make", &["made", "makes", "making"]),
    ("move", &["moved", "moves", "moving"]),
    ("refactor", &["refactored", "refactoring", "refactors"]),
    ("remove", &["removed", "removes", "removing"]),
    ("rename", &["renamed", "renames", "renaming"]),
    ("replace", &["replaced", "replaces", "replacing"]),
    ("update", &["updated", "updates", "updating"]),
    ("use", &["used", "uses", "using"]),
];

/// Returns "add" for "added", and `None` for words that need no change.
pub(crate) fn imperative_of(word: &str) -> Option<&'static str> {
    VERBS
        .iter()
        .find(|(_, forms)| forms.contains(&word))
        .map(|&(verb, _)| verb)
}

pub(crate) fn is_imperative(word: &str) -> bool {
    VERBS.iter().any(|&(verb, _)| verb == word)
}
