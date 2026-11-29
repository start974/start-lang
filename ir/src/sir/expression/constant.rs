use crate::builtin::Integer;
use crate::token;
use num_bigint::BigInt;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true` / `false`
    Bool(bool),
    /// a number: its value, and the type written after its digits, its suffix
    /// (`42u8`)
    Number {
        value: BigInt,
        suffix: Option<Integer>,
    },
    Character(char),
}

impl From<bool> for Constant {
    fn from(b: bool) -> Constant {
        Constant::Bool(b)
    }
}

/// a number without suffix
impl From<BigInt> for Constant {
    fn from(value: BigInt) -> Constant {
        Constant::Number {
            value,
            suffix: None,
        }
    }
}

/// a number as the lexer read it: its value and its suffix, not its text
impl From<token::Number> for Constant {
    fn from(number: token::Number) -> Constant {
        Constant::Number {
            value: number.value.into(),
            suffix: number.suffix,
        }
    }
}

impl From<char> for Constant {
    fn from(c: char) -> Constant {
        Constant::Character(c)
    }
}
