use crate::location::{Span, Spanned};
use crate::sir::Node;

pub mod definition;

pub use crate::common::BuiltinType;

// ============================================================================
// Type
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(Node<BuiltinType>),
    /// use of a type name, not resolved
    Variable(Node<String>),
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Type::Variable(var) => var.span(),
            Type::Builtin(builtin) => builtin.span(),
        }
    }
}
