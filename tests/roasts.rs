use commit_roast::{check, roast};

#[test]
fn the_same_seed_gives_the_same_roast() {
    let problems = check("fix stuff");

    assert_eq!(roast(&problems, 7), roast(&problems, 7));
}

#[test]
fn different_seeds_give_different_roasts() {
    for message in ["", "wip", "css", "add login page", "feat: add login page"] {
        let problems = check(message);
        assert_ne!(roast(&problems, 0), roast(&problems, 1), "{message:?}");
    }
}

#[test]
fn roasts_the_worst_problem() {
    let vague = check("fix: stuff");
    let vague_without_type = check("fix stuff");

    assert_eq!(roast(&vague, 3), roast(&vague_without_type, 3));
}

#[test]
fn any_seed_is_safe() {
    roast(&check("fix stuff"), u64::MAX);
    roast(&[], u64::MAX);
}
