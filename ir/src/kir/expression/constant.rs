use crate::builtin::{Type as BuiltinType, Unsigned};
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression; the type of a number
/// without suffix is found by the inference
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true`, `false`
    Bool(bool),
    /// the value of the number, and the type of its suffix (`42u8`)
    Number(BigUint, Option<Unsigned>),
    Character(char),
}

impl Constant {
    /// type of the constant if it is written: the one of a boolean, of a
    /// character, or the suffix of a number; none for a number without suffix,
    /// its type is found by the inference
    pub fn ty(&self) -> Option<BuiltinType> {
        match self {
            Constant::Number(_, Some(ty)) => Some((*ty).into()),
            Constant::Number(_, None) => None,
            Constant::Bool(_) => Some(BuiltinType::Bool),
            Constant::Character(_) => Some(BuiltinType::Char),
        }
    }
}
