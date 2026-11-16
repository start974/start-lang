use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::{Constant, ExprId, Names, Node, PrettyIn, Type, Typed};
use pp::pretty::*;

pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// typed expression, its span the one of the source it comes from; `e : ty`
/// leaves `e` with the type `ty`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// use of a definition, of its type
    Variable(Node<ExprId>, Type),

    /// constant, of its builtin type
    Constant(Constant),
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var, _) => var.span(),
            Expression::Constant(c) => c.span(),
        }
    }
}

impl Typed for Expression {
    fn ty(&self) -> &Type {
        match self {
            Expression::Variable(_, ty) => ty,
            Expression::Constant(c) => c.ty().into(),
        }
    }
}

impl PrettyIn for Expression {
    fn pretty_in<'a, N>(&'a self, names: &'a N, theme: &Theme) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self {
            Expression::Constant(c) => c.pretty(theme),
            Expression::Variable(var, _) => theme.expr_var(&reference(names, var.value)),
        }
    }
}
