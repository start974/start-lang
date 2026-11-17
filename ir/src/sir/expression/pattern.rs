use crate::location::Spanned;
use crate::sir::Node;

// ============================================================================
// Pattern
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Pattern {
    /// the name defined
    Variable(Node<String>),
}
