use crate::builtin::BuiltinType;
use crate::builtin::UInt;
use crate::kir::Node;
use crate::location::Spanned;

// ============================================================================
// Constant
// ============================================================================

/// constant, with its span; `tir` keeps it as it is
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Constant {
    /// `true`, `false`
    Bool(Node<bool>),
    Number(Node<UInt>),
    Character(Node<char>),
}

impl Constant {
    /// type of the constant: a number has the smallest type that holds it
    pub fn ty(&self) -> BuiltinType {
        match self {
            Constant::Number(n) => n.value.ty().into(),
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}
