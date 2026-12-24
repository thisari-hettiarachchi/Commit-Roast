use std::collections::HashSet;

use commit_roast::{Spice, check, roast};

const LEVELS: [Spice; 3] = [Spice::Mild, Spice::Medium, Spice::Savage];

/// One message for each problem that can be the worst one, and a good one.
const MESSAGES: [&str; 9] = [
    "",
    "wip",
    "css",
    "feat: add a first line that goes on and on until nobody wants to read it any more",
    "fix: LOGIN PAGE CRASH",
    "add login page",
    "feat: added login page",
    "feat: add login page.",
    "feat: add login page",
];

#[test]
fn the_same_seed_gives_the_same_roast() {
    let problems = check("fix stuff");

    for spice in LEVELS {
        assert_eq!(roast(&problems, spice, 7), roast(&problems, spice, 7));
    }
}

#[test]
fn every_roast_is_used_only_once() {
    let mut seen = HashSet::new();
    for message in MESSAGES {
        let problems = check(message);
        for spice in LEVELS {
            let lines: HashSet<_> = (0..100).map(|seed| roast(&problems, spice, seed)).collect();
            assert!(lines.len() >= 3, "{message:?} needs more {spice:?} lines");
            for line in lines {
                assert!(seen.insert(line), "used twice: {line}");
            }
        }
    }
}

#[test]
fn roasts_the_worst_problem() {
    let vague = check("fix: stuff");
    let vague_without_type = check("fix stuff");

    assert_eq!(
        roast(&vague, Spice::Medium, 3),
        roast(&vague_without_type, Spice::Medium, 3)
    );
}

#[test]
fn any_seed_is_safe() {
    roast(&check("fix stuff"), Spice::Savage, u64::MAX);
    roast(&[], Spice::Mild, u64::MAX);
}
