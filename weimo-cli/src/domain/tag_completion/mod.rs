mod accept;
mod model;
mod resolve;

#[cfg(test)]
mod tests;

pub use self::accept::{accept_space_after_trailing_slash, accept_suggestion};
pub use self::model::{AcceptedTagCompletion, TagCompletionSession, TagCompletionSuggestion};
pub use self::resolve::session_for_cursor;
