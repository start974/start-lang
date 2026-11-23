use crate::location::Spanned;
use crate::sir::Node;
use bignum::BUint;

// ============================================================================
// Constant
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Constant {
    /// `true` / `false`
    Bool(Node<bool>),
    Number(Node<BUint>),
    Character(Node<char>),
}
