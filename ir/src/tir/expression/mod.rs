use crate::location::{Span, Spanned};
use crate::tir::{Constant, ExprId, Node, Type, Typed};

pub mod constant;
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
    Constant(Node<Constant>),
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
    fn ty(&self) -> Type {
        match self {
            Expression::Variable(_, ty) => *ty,
            Expression::Constant(c) => Type::Builtin(c.value.ty()),
        }
    }
}
