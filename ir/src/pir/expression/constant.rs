use crate::location::{Span, Spanned};
use crate::token::Token;
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

#[derive(Debug, Clone)]
pub enum Constant {
    /// `true`, `false`
    Bool(Token<bool>),
    Number(Token<BigUint>),
    Character(Token<char>),
}

impl From<Token<bool>> for Constant {
    fn from(value: Token<bool>) -> Self {
        Constant::Bool(value)
    }
}

impl From<Token<BigUint>> for Constant {
    fn from(value: Token<BigUint>) -> Self {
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
