//! Rules, roasts and suggestions for Git commit messages.

mod files;
mod message;
mod roasts;
mod rules;
mod suggest;
mod verbs;

pub use files::{Change, ChangeKind};
pub use message::subject;
pub use roasts::roast;
pub use rules::{Problem, check, score};
pub use suggest::suggest;
