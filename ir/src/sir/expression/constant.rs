use crate::location::{Span, Spanned};
use crate::sir::Node;
use num_bigint::BigUint;
use pp::pretty::*;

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

impl Pretty for Constant {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Constant::Bool(b) => theme.expr_var(&b.value),
            Constant::Number(n) => theme.number(&n.value),
            Constant::Character(c) => theme.character(c.value),
        }
    }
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
