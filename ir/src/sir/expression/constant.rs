use crate::location::{Span, Spanned};
use crate::sir::Node;
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true` / `false`
    Bool(Node<bool>),
    Number(Node<BigUint>),
    Character(Node<char>),
}

impl Spanned for Constant {
    fn span(&self) -> Span {
        match self {
            Constant::Number(n) => n.span(),
            Constant::Character(c) => c.span(),
            Constant::Bool(b) => b.span(),
        }
    }
}
