use crate::builtin::BuiltinType;
use crate::kir::Node;
use crate::location::Spanned;
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant, with its span; `tir` keeps it as it is
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Constant {
    /// `true`, `false`
    Bool(Node<bool>),
    Number(Node<BigUint>),
    Character(Node<char>),
}

impl Constant {
    /// type of the constant
    pub fn ty(&self) -> BuiltinType {
        match self {
            Constant::Number(_) => BuiltinType::Nat,
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}
