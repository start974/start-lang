use crate::builtin::UInt;
use crate::location::Spanned;
use crate::sir::Node;

// ============================================================================
// Constant
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Constant {
    /// `true` / `false`
    Bool(Node<bool>),
    Number(Node<UInt>),
    Character(Node<char>),
}
