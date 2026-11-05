use crate::location::{Span, Spanned};
use crate::sir::Node;
use num_bigint::BigUint;
use pp::pretty::*;

use crate::common::BuiltinConstant;

// ============================================================================
// Constant
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `__Constant_true__` / `__Constant_false__`
    Bool(Node<bool>),
    Number(Node<BigUint>),
    Character(Node<char>),
}

impl Pretty for Constant {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Constant::Bool(b) => theme.expr_var(&BuiltinConstant::from(b.value).source_name()),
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
