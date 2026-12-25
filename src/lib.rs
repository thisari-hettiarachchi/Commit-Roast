//! Rules, roasts and suggestions for Git commit messages.

mod details;
mod files;
mod hints;
mod lists;
mod message;
mod notes;
mod roasts;
mod rules;
mod secrets;
mod split;
mod suggest;
mod symbols;
mod verbs;

pub use details::generate;
pub use files::{Change, ChangeKind};
pub use hints::Hints;
pub use message::{TYPES, is_generated, subject, without_comments};
pub use roasts::{Spice, roast};
pub use rules::{Problem, check, score};
pub use secrets::{Secret, find_secrets};
pub use split::{Part, split};
pub use suggest::suggest;
