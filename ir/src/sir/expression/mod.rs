use crate::location::{Span, Spanned};
use crate::sir::{Constant, Node, Type};
use pp::pretty::*;

pub mod constant;
pub mod definition;
pub mod pattern;

// ============================================================================
// Expression Kind
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    /// use of a name, not resolved
    Variable(Node<String>),

    Constant(Constant),

    /// `(expr : ty)`
    Typed {
        expr: Box<Expression>,
        ty: Type,
    },
}

// ============================================================================
// Expression
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}

impl Pretty for Expression {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match &self.kind {
            ExpressionKind::Variable(var) => theme.expr_var(&var.value),
            ExpressionKind::Constant(c) => c.pretty(theme),
            ExpressionKind::Typed { expr, ty } => theme
                .operator(&"(")
                .append(expr.pretty(theme))
                .append(Doc::space())
                .append(theme.operator(&":"))
                .append(Doc::space())
                .append(ty.pretty(theme))
                .append(theme.operator(&")")),
        }
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        self.span
    }
}
