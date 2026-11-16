use crate::location::{Span, Spanned};
use crate::token::{Number, Token};

// ============================================================================
// Constant
// ============================================================================

#[derive(Debug, Clone)]
pub enum Constant {
    /// `true`, `false`
    Bool(Token<bool>),
    /// as written: its value and its text
    Number(Token<Number>),
    Character(Token<char>),
}

impl From<Token<bool>> for Constant {
    fn from(value: Token<bool>) -> Self {
        Constant::Bool(value)
    }
}

impl From<Token<Number>> for Constant {
    fn from(value: Token<Number>) -> Self {
        Constant::Number(value)
    }
}

impl From<Token<char>> for Constant {
    fn from(value: Token<char>) -> Self {
        Constant::Character(value)
    }
}

impl Spanned for Constant {
    fn span(&self) -> Span {
        match self {
            Constant::Number(n) => n.span(),
            Constant::Character(c) => c.span(),
            Constant::Bool(b) => b.span(),
        }
    }
}
