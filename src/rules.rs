use crate::message::{split_type, subject, words};
use crate::verbs::imperative_of;

const MAX_SUBJECT_CHARS: usize = 72;

/// A message made only of these words says nothing about the change.
const VAGUE_WORDS: &[&str] = &[
    "a",
    "again",
    "and",
    "asdf",
    "bug",
    "bugs",
    "change",
    "changed",
    "changes",
    "code",
    "commit",
    "done",
    "edit",
    "edits",
    "final",
    "fix",
    "fixed",
    "fixes",
    "fixing",
    "improvements",
    "issue",
    "issues",
    "it",
    "minor",
    "misc",
    "more",
    "now",
    "oops",
    "please",
    "small",
    "some",
    "stuff",
    "temp",
    "test",
    "the",
    "thing",
    "things",
    "tweak",
    "tweaks",
    "update",
    "updated",
    "updates",
    "updating",
    "wip",
    "work",
    "working",
    "works",
];

/// Something wrong with a commit message, from worst to mildest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Empty,
    Vague,
    TooShort,
    TooLong,
    Shouting,
    NoType,
    NotImperative,
    TrailingPeriod,
}

impl Problem {
    /// A short explanation of what to do about the problem.
    pub fn advice(self) -> &'static str {
        match self {
            Self::Empty => "Empty: write what changed",
            Self::Vague => "Too vague: say what you changed",
            Self::TooShort => "Too short: one word is not enough",
            Self::TooLong => "Too long: keep the first line to 72 characters",
            Self::Shouting => "Shouting: turn off caps lock",
            Self::NoType => "No type: start with feat:, fix:, docs: or similar",
            Self::NotImperative => "Not imperative: write \"add\", not \"added\" or \"adds\"",
            Self::TrailingPeriod => "Ends with a period: leave it out",
        }
    }

    fn penalty(self) -> u8 {
        match self {
            Self::Empty => 10,
            Self::Vague => 6,
            Self::TooShort => 4,
            Self::TooLong | Self::Shouting => 3,
            Self::NoType | Self::NotImperative => 2,
            Self::TrailingPeriod => 1,
        }
    }
}

/// Finds the problems in a commit message, worst first.
///
/// Only the first line with text is checked.
pub fn check(message: &str) -> Vec<Problem> {
    let subject = subject(message);
    let typed = split_type(subject);
    let description = typed.as_ref().map_or(subject, |typed| typed.description);

    if description.is_empty() {
        return vec![Problem::Empty];
    }

    let vague = is_vague(description);
    let found = [
        (vague, Problem::Vague),
        (!vague && is_too_short(description), Problem::TooShort),
        (
            subject.chars().count() > MAX_SUBJECT_CHARS,
            Problem::TooLong,
        ),
        (is_shouting(description), Problem::Shouting),
        (typed.is_none(), Problem::NoType),
        (is_not_imperative(description), Problem::NotImperative),
        (description.ends_with('.'), Problem::TrailingPeriod),
    ];

    found
        .into_iter()
        .filter_map(|(present, problem)| present.then_some(problem))
        .collect()
}

/// Scores a message out of 10. Only an empty message gets 0.
pub fn score(problems: &[Problem]) -> u8 {
    if problems.contains(&Problem::Empty) {
        return 0;
    }
    let penalty: u8 = problems.iter().map(|problem| problem.penalty()).sum();
    10u8.saturating_sub(penalty).max(1)
}

/// Also true for text with no words at all, such as "...".
pub(crate) fn is_vague(description: &str) -> bool {
    words(description).all(|word| VAGUE_WORDS.contains(&word.as_str()))
}

/// Only ASCII, because some languages do not put spaces between words.
pub(crate) fn is_too_short(description: &str) -> bool {
    description.is_ascii() && words(description).count() < 2
}

/// Needs two words, so a lone acronym such as "CSS" is fine.
pub(crate) fn is_shouting(description: &str) -> bool {
    let mut letters = description.chars().filter(|c| c.is_alphabetic()).peekable();
    words(description).count() > 1
        && letters.peek().is_some()
        && letters.all(|letter| letter.is_uppercase())
}

fn is_not_imperative(description: &str) -> bool {
    words(description)
        .next()
        .is_some_and(|word| imperative_of(&word).is_some())
}
