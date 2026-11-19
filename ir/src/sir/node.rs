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
