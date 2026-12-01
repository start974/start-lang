use crate::location::Spanned;
use crate::token::{Decimal, Number, Token};

// ============================================================================
// Constant
// ============================================================================

#[derive(Debug, Clone, Spanned)]
pub enum Constant {
    /// `true`, `false`
    Bool(Token<bool>),
    /// as written: its value and its text
    Number(Token<Number>),
    /// a number with a point, as written
    Decimal(Token<Decimal>),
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

impl From<Token<Decimal>> for Constant {
    fn from(value: Token<Decimal>) -> Self {
        Constant::Decimal(value)
    }
}

impl From<Token<char>> for Constant {
    fn from(value: Token<char>) -> Self {
        Constant::Character(value)
    }
}
