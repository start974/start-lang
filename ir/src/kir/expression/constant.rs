use crate::builtin::{BuiltinType, Unsigned};
use bignum::BUint;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression; a number is typed by
/// `tir`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true`, `false`
    Bool(bool),
    Number(BUint),
    Character(char),
}

impl Constant {
    /// type of the constant: a number has the smallest type that holds it,
    /// none if it is above `u128::MAX`
    pub fn ty(&self) -> Option<BuiltinType> {
        match self {
            Constant::Number(n) => Unsigned::smallest(n).map(BuiltinType::from),
            Constant::Bool(_) => Some(BuiltinType::Bool),
            Constant::Character(_) => Some(BuiltinType::Char),
        }
    }
}
