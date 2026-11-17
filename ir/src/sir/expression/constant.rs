use crate::location::Spanned;
use crate::sir::Node;
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Constant {
    /// `true` / `false`
    Bool(Node<bool>),
    Number(Node<BigUint>),
    Character(Node<char>),
}
