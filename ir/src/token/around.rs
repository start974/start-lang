//! The trivia around a token: what is written before it, and the comments after it.

use crate::token::Trivia;

// ============================================================================
// Around
// ============================================================================

/// the trivia around a token
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Around {
    /// trivia written before, in order
    pub(super) leading: Vec<Trivia>,
    /// comments written after it on its line, in order: only after the `.`
    /// of a command, so that they document nothing after it
    pub(super) trailing: Vec<Trivia>,
}

impl Around {
    /// `leading` and `trailing`, none if both are empty
    pub(super) fn of(leading: Vec<Trivia>, trailing: Vec<Trivia>) -> Option<Box<Around>> {
        (!leading.is_empty() || !trailing.is_empty())
            .then(|| Box::new(Around { leading, trailing }))
    }
}
