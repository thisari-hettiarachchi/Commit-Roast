//! Rules and roasts for Git commit messages.

mod message;
mod roasts;
mod rules;

pub use message::subject;
pub use roasts::roast;
pub use rules::{Problem, check, score};
