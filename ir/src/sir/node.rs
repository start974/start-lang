//! A node: a value with its span.

use crate::location::{Span, Spanned};

// ============================================================================
// Node
// ============================================================================

/// a value with its span
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node<T> {
    pub value: T,
    pub span: Span,
}

impl<T> Node<T> {
    /// the node of `f(value)`, at the same span
    pub fn map<U, F>(self, f: F) -> Node<U>
    where
        F: FnOnce(T) -> U,
    {
        Node {
            value: f(self.value),
            span: self.span,
        }
    }
}

impl<T> Spanned for Node<T> {
    fn span(&self) -> Span {
        self.span
    }
}

/// the value and span of a token, without its trivia
impl<T: Clone> From<&crate::token::Token<T>> for Node<T> {
    fn from(token: &crate::token::Token<T>) -> Self {
        Node {
            value: token.value.clone(),
            span: token.span,
        }
    }
}
