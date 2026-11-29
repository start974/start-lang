use crate::kir::{Constant, ExprId, Node, Scope, Type};
use crate::location::{Span, Spanned};

pub mod constant;
pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// expression: built by `variable`, `constant`, `typed` or `error`, so a use is
/// always of a definition of its scope. Its span is the one of its nodes:
/// the parentheses, gone with the lowering, are not in it
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// use of a definition, resolved by the resolution
    Variable(Node<ExprId>),

    /// constant
    Constant(Node<Constant>),

    /// expression restricted to a type: `e : ty`
    Typed { expr: Box<Expression>, ty: Type },

    /// what the resolution could not build, at its span: its error is
    /// reported, the passes after it do not report it again
    Error(Span),
}

impl Expression {
    /// a use of the expression definition `var`; panics if `scope` does not
    /// have it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Expression::Variable(var)
    }

    /// the constant `c`
    pub fn constant(c: Node<Constant>) -> Self {
        Expression::Constant(c)
    }

    /// `expr : ty`
    pub fn typed(expr: Expression, ty: Type) -> Self {
        Expression::Typed {
            expr: Box::new(expr),
            ty,
        }
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Expression::Error(span)
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var) => var.span(),
            Expression::Constant(c) => c.span(),
            Expression::Typed { expr, ty } => expr.span() + ty.span(),
            Expression::Error(span) => *span,
        }
    }
}
