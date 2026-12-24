use crate::Problem;

const COMPLIMENTS: &[&str] = &[
    "Look at you, writing messages like someone who reads them.",
    "Clear, tidy and useful. I have nothing. This is awkward.",
    "Future you just smiled and has no idea why.",
    "I came here to roast and left with notes.",
    "This one could go in the documentation. I hate it.",
];

fn lines(problem: Problem) -> &'static [&'static str] {
    match problem {
        Problem::Empty => &[
            "Silence. Bold choice for a permanent record.",
            "Even git log deserves a bedtime story.",
            "The commit equivalent of a blank stare.",
            "Nothing to read, so at least there are no typos.",
        ],
        Problem::Vague => &[
            "You left the detective work to future you.",
            "Technically a message. So is a dial tone.",
            "This could describe any commit since 2005.",
            "git blame is going to need a therapist.",
            "Horoscopes are more specific than this.",
            "The diff is now the documentation. Congratulations.",
        ],
        Problem::TooShort => &[
            "Were you being charged by the letter?",
            "That is a tag, not a message.",
            "One word. The trailer was longer than the film.",
            "Smoke signals carry more detail.",
        ],
        Problem::TooLong => &[
            "Save some words for the novel.",
            "The first line needs a table of contents.",
            "git log just asked for a wider monitor.",
            "Somewhere in there is a great short message.",
        ],
        Problem::Shouting => &[
            "Git can hear you. So can the neighbours.",
            "Caps lock is a key, not a personality.",
            "The code compiled. No need to alert the coast guard.",
            "Inside voice, please. This is a repository.",
        ],
        Problem::NoType => &[
            "Is it a feature? A fix? A cry for help?",
            "So close. It just needs a type at the front.",
            "Your changelog generator just shrugged.",
            "A mystery genre commit. Try labelling the shelf.",
        ],
        Problem::NotImperative => &[
            "Git gives orders. This is a diary entry.",
            "A commit message is a command, not a memoir.",
            "Nice story. Now say it like you mean it.",
            "Tell the code what to do, not how your day went.",
        ],
        Problem::TrailingPeriod => &[
            "So good, until that full stop.",
            "That period used up a perfectly good character.",
            "Ending with a period. Very final. Very formal.",
            "Subject lines are headlines. Headlines do not do that.",
        ],
    }
}

/// Picks a roast for the worst problem, or a compliment if there is none.
///
/// The same seed always picks the same line.
pub fn roast(problems: &[Problem], seed: u64) -> &'static str {
    let choices = problems.first().map_or(COMPLIMENTS, |&worst| lines(worst));
    let index = seed % choices.len() as u64;
    choices[index as usize]
}
