use crate::kir::{Constant, ExprId, Node, Scope, Type};
use crate::location::{Span, Spanned};

pub mod constant;
pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// what an `Expression` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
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

/// expression: built by `variable`, `constant`, `typed` or `error` only, so a use is
/// always of a definition of its scope. Its span is the one of its nodes:
/// the parentheses, gone with the lowering, are not in it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression(ExpressionKind);

impl Expression {
    /// a use of the expression definition `var`; panics if `scope` does not
    /// have it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Expression(ExpressionKind::Variable(var))
    }

    /// the constant `c`
    pub fn constant(c: Node<Constant>) -> Self {
        Expression(ExpressionKind::Constant(c))
    }

    /// `expr : ty`
    pub fn typed(expr: Expression, ty: Type) -> Self {
        Expression(ExpressionKind::Typed {
            expr: Box::new(expr),
            ty,
        })
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Expression(ExpressionKind::Error(span))
    }

    /// what it is
    pub fn kind(&self) -> &ExpressionKind {
        &self.0
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self.kind() {
            ExpressionKind::Variable(var) => var.span(),
            ExpressionKind::Constant(c) => c.span(),
            ExpressionKind::Typed { expr, ty } => expr.span() + ty.span(),
            ExpressionKind::Error(span) => *span,
        }
    }
}
