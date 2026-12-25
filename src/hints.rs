//! What the files cannot say: why they changed.

use crate::message::words;

/// What is known about a change besides its files. Everything is optional.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hints<'a> {
    /// The type that the user chose, such as `fix`.
    pub kind: Option<&'a str>,
    /// Why the change was made, in the user's words.
    pub reason: &'a str,
    /// The current branch, such as `fix/login-crash`.
    pub branch: &'a str,
}

/// Words that people use when something did not work.
const FIX_WORDS: &[&str] = &[
    "broke",
    "broken",
    "bug",
    "bugs",
    "crash",
    "crashed",
    "crashes",
    "crashing",
    "fail",
    "failed",
    "failing",
    "fails",
    "fix",
    "fixed",
    "fixes",
    "fixing",
    "incorrect",
    "regression",
    "wrong",
];

pub(crate) fn sounds_like_a_fix(text: &str) -> bool {
    words(text).any(|word| FIX_WORDS.contains(&word.as_str()))
}

impl Hints<'_> {
    /// The reason on one line, or nothing if there is none.
    pub(crate) fn reason_line(&self) -> Option<String> {
        let line = self.reason.split_whitespace().collect::<Vec<_>>().join(" ");
        (!line.is_empty()).then_some(line)
    }

    /// Guesses the type from the reason, then from the branch.
    pub(crate) fn guess_type(&self) -> Option<&'static str> {
        if sounds_like_a_fix(self.reason) {
            return Some("fix");
        }
        // Docs, tests and CI are left out, because the files show those better.
        let (folders, _) = self.branch.rsplit_once('/')?;
        folders
            .split('/')
            .find_map(|folder| match folder.to_lowercase().as_str() {
                "bug" | "bugfix" | "fix" | "hotfix" => Some("fix"),
                "feat" | "feature" => Some("feat"),
                "perf" => Some("perf"),
                "refactor" => Some("refactor"),
                "style" => Some("style"),
                _ => None,
            })
    }
}
