use clap::ValueEnum;

use crate::Problem;

/// How harsh the roasts are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Spice {
    /// Friendly teasing
    Mild,
    /// A proper roast
    #[default]
    Medium,
    /// No mercy for the message
    Savage,
}

/// Picks a roast for the worst problem, or a compliment if there is none.
///
/// The same seed always picks the same line.
pub fn roast(problems: &[Problem], spice: Spice, seed: u64) -> &'static str {
    let worst = problems.first().copied();
    let choices = match spice {
        Spice::Mild => mild(worst),
        Spice::Medium => medium(worst),
        Spice::Savage => savage(worst),
    };
    let index = seed % choices.len() as u64;
    choices[index as usize]
}

// Roasts are about the message, never about the person who wrote it.

fn mild(worst: Option<Problem>) -> &'static [&'static str] {
    match worst {
        None => &[
            "Lovely. Future readers say thank you.",
            "Nice one. Nothing to add.",
            "This is what a good message looks like.",
        ],
        Some(Problem::Empty) => &[
            "Looks like the words are still on their way.",
            "A blank page is just a good message waiting to happen.",
            "It is a bit quiet in here.",
        ],
        Some(Problem::Vague) => &[
            "A few more details would make this great.",
            "Good start. What changed, though?",
            "The reader is curious. Give them a hint.",
        ],
        Some(Problem::TooShort) => &[
            "Short and sweet, but mostly short.",
            "One more word would be good company for this one.",
            "This message has room to grow.",
        ],
        Some(Problem::TooLong) => &[
            "Lots of good detail. Some of it could move to the body.",
            "A small trim and this will fit nicely.",
            "Great story. The first line only needs the title.",
        ],
        Some(Problem::Shouting) => &[
            "Lowercase works just as well, and it is calmer.",
            "Exciting news, but we can whisper it.",
            "Caps lock may have been left on.",
        ],
        Some(Problem::NoType) => &[
            "Almost there. A type at the front would finish it.",
            "Good message. It just forgot its name tag.",
            "Add a small label and this one is ready.",
        ],
        Some(Problem::NotImperative) => &[
            "Nearly perfect. Try it as an instruction.",
            "Tiny change: say what the commit does, not what was done.",
            "The verb wants to be in the present.",
        ],
        Some(Problem::TrailingPeriod) => &[
            "Very close. The full stop can take the day off.",
            "One tiny dot away from perfect.",
            "Great line. It does not need the period.",
        ],
    }
}

fn medium(worst: Option<Problem>) -> &'static [&'static str] {
    match worst {
        None => &[
            "Look at you, writing messages like someone who reads them.",
            "Clear, tidy and useful. I have nothing. This is awkward.",
            "Future you just smiled and has no idea why.",
            "I came here to roast and left with notes.",
            "This one could go in the documentation. I hate it.",
        ],
        Some(Problem::Empty) => &[
            "Silence. Bold choice for a permanent record.",
            "Even git log deserves a bedtime story.",
            "The commit equivalent of a blank stare.",
            "Nothing to read, so at least there are no typos.",
        ],
        Some(Problem::Vague) => &[
            "You left the detective work to future you.",
            "Technically a message. So is a dial tone.",
            "This could describe any commit since 2005.",
            "git blame is going to need a therapist.",
            "Horoscopes are more specific than this.",
            "The diff is now the documentation. Congratulations.",
        ],
        Some(Problem::TooShort) => &[
            "Were you being charged by the letter?",
            "That is a tag, not a message.",
            "One word. The trailer was longer than the film.",
            "Smoke signals carry more detail.",
        ],
        Some(Problem::TooLong) => &[
            "Save some words for the novel.",
            "The first line needs a table of contents.",
            "git log just asked for a wider monitor.",
            "Somewhere in there is a great short message.",
        ],
        Some(Problem::Shouting) => &[
            "Git can hear you. So can the neighbours.",
            "Caps lock is a key, not a personality.",
            "The code compiled. No need to alert the coast guard.",
            "Inside voice, please. This is a repository.",
        ],
        Some(Problem::NoType) => &[
            "Is it a feature? A fix? A cry for help?",
            "So close. It just needs a type at the front.",
            "Your changelog generator just shrugged.",
            "A mystery genre commit. Try labelling the shelf.",
        ],
        Some(Problem::NotImperative) => &[
            "Git gives orders. This is a diary entry.",
            "A commit message is a command, not a memoir.",
            "Nice story. Now say it like you mean it.",
            "Tell the code what to do, not how your day went.",
        ],
        Some(Problem::TrailingPeriod) => &[
            "So good, until that full stop.",
            "That period used up a perfectly good character.",
            "Ending with a period. Very final. Very formal.",
            "Subject lines are headlines. Headlines do not do that.",
        ],
    }
}

fn savage(worst: Option<Problem>) -> &'static [&'static str] {
    match worst {
        None => &[
            "Disgustingly good. Get out.",
            "I sharpened my knives for this? Rude.",
            "Fine. It is perfect. I will be crying in the reflog.",
        ],
        Some(Problem::Empty) => &[
            "Nothing. Not even an effort to be bad.",
            "The void called. It wants its commit message back.",
            "An empty message for what I can only assume is an empty diff.",
            "This message was so bad it deleted itself.",
        ],
        Some(Problem::Vague) => &[
            "A cat on the keyboard would have leaked more information.",
            "This message is why git revert exists.",
            "Lorem ipsum has more to say than this.",
            "Somewhere, a future git bisect just burst into tears.",
            "The keyboard was right there and this is what came out.",
            "I have read merge conflicts with a clearer plot.",
        ],
        Some(Problem::TooShort) => &[
            "The commit hash is longer and explains more.",
            "One word, and it was not even a good one.",
            "This is not a message. It is a sneeze.",
            "Fortune cookies are embarrassed for this message.",
        ],
        Some(Problem::TooLong) => &[
            "Terms and conditions have better pacing.",
            "I aged reading this. The branch went stale.",
            "This subject line needs its own pull request.",
            "Nobody has ever finished reading this, including git.",
        ],
        Some(Problem::Shouting) => &[
            "THIS IS HOW IT SOUNDS. NOBODY LIKES IT.",
            "All that volume and still nothing worth hearing.",
            "Reads like a ransom note for a semicolon.",
            "Even the production alerts asked it to calm down.",
        ],
        Some(Problem::NoType) => &[
            "No type, no shame, no chance in the changelog.",
            "Conventional Commits has left the chat.",
            "Unlabelled, like the box nobody opens after moving house.",
            "Four letters of effort were missing: feat.",
        ],
        Some(Problem::NotImperative) => &[
            "Dear diary, today I ignored the imperative mood.",
            "Past tense, like the respect this message once had.",
            "Git asked for an order and got a holiday postcard.",
            "This verb form failed code review and grammar class.",
        ],
        Some(Problem::TrailingPeriod) => &[
            "One period. The whole message, ruined. Hope it was worth it.",
            "That dot does less work than a disabled test.",
            "Everything was fine and then punctuation happened.",
            "The full stop is the only thing here that knew when to quit.",
        ],
    }
}
