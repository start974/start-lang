use crate::builtin::BuiltinType;
use crate::kir::Node;
use crate::location::Spanned;
use crate::number::UInt;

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
    /// type of the constant
    pub fn ty(&self) -> BuiltinType {
        match self {
            // shortcut: placeholder, a literal has no type of its own; step 3 (inference)
            Constant::Number(_) => BuiltinType::U64,
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}
