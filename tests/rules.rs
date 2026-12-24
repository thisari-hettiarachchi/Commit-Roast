use commit_roast::Problem::{
    self, Empty, NoType, NotImperative, Shouting, TooLong, TooShort, TrailingPeriod, Vague,
};
use commit_roast::{check, score};

#[track_caller]
fn assert_problems(message: &str, expected: &[Problem]) {
    assert_eq!(check(message), expected, "message: {message:?}");
}

#[test]
fn good_messages_have_no_problems() {
    for message in [
        "feat: add login page",
        "fix(auth): handle expired tokens",
        "feat(api)!: drop support for v1 clients",
        "Fix: handle expired tokens",
        "docs: fix typo in README",
        "fix: update login button color",
        "feat: embed video player",
        "feat: 添加登录页面",
        "fix: handle expired tokens\n\nFixed stuff. More stuff.",
    ] {
        assert_problems(message, &[]);
    }
}

#[test]
fn finds_empty_messages() {
    assert_problems("", &[Empty]);
    assert_problems(" \n\t\n", &[Empty]);
    assert_problems("fix:", &[Empty]);
}

#[test]
fn finds_vague_messages() {
    assert_problems("update", &[Vague, NoType]);
    assert_problems("fix stuff", &[Vague, NoType]);
    assert_problems("WIP", &[Vague, NoType]);
    assert_problems("fix: some more changes", &[Vague]);
    assert_problems("chore: update, again!", &[Vague]);
}

#[test]
fn finds_messages_that_are_too_short() {
    assert_problems("css", &[TooShort, NoType]);
    assert_problems("docs: readme", &[TooShort]);
}

#[test]
fn allows_72_characters_in_the_subject() {
    let longest = format!("feat: add {}", "é".repeat(62));
    assert_eq!(longest.chars().count(), 72);

    assert_problems(&longest, &[]);
    assert_problems(&format!("{longest}é"), &[TooLong]);
}

#[test]
fn finds_missing_or_unknown_types() {
    assert_problems("add login page", &[NoType]);
    assert_problems("login: add remember me box", &[NoType]);
    assert_problems("feat add: login page", &[NoType]);
}

#[test]
fn finds_verbs_that_are_not_imperative() {
    assert_problems("feat: added login page", &[NotImperative]);
    assert_problems("feat: Adds login page", &[NotImperative]);
    assert_problems("feat: adding login page", &[NotImperative]);
}

#[test]
fn finds_trailing_periods() {
    assert_problems("feat: add login page.", &[TrailingPeriod]);
}

#[test]
fn finds_shouting() {
    assert_problems("fix: LOGIN PAGE CRASH", &[Shouting]);
    assert_problems("FIX THE BUG", &[Vague, Shouting, NoType]);
    assert_problems("docs: add API and CLI notes", &[]);
}

#[test]
fn uses_the_first_line_with_text() {
    assert_problems("\n\n  fix stuff  \r\nmore detail", &[Vague, NoType]);
}

#[test]
fn scores_messages_out_of_ten() {
    let score_of = |message| score(&check(message));

    assert_eq!(score_of("feat: add login page"), 10);
    assert_eq!(score_of("feat: add login page."), 9);
    assert_eq!(score_of("fix stuff"), 2);
    assert_eq!(score_of("FIX STUFF."), 1);
    assert_eq!(score_of(""), 0);
}
