use crate::location::Spanned;
use crate::sir::Node;

pub mod definition;

pub use crate::builtin::Type as BuiltinType;

// ============================================================================
// Type
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Type {
    Builtin(Node<BuiltinType>),
    /// use of a type name, not resolved
    Variable(Node<String>),
}
