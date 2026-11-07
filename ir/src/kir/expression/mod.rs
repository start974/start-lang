use crate::kir::{Constant, ExprId, Node, PrettyIn, Program, Type};
use crate::location::{Span, Spanned};
use pp::pretty::*;

pub mod constant;
pub mod definition;
pub mod scope;

// ============================================================================
// Expression
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    /// use of a definition, resolved by the resolution
    Variable(Node<ExprId>),

    /// constant
    Constant(Constant),

    /// expression restricted to a type: `e : ty`
    Typed { expr: Box<Expression>, ty: Type },
}

/// expression, with the span of the source it comes from
/// (parentheses included)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}

impl PrettyIn for Expression {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        match &self.kind {
            ExpressionKind::Variable(var) => theme.expr_var(&program.reference(var.value)),
            ExpressionKind::Constant(c) => c.pretty(theme),
            // always in parentheses: no precedence to know when they can go
            ExpressionKind::Typed { expr, ty } => theme
                .operator(&"(")
                .append(expr.pretty_in(program, theme))
                .append(Doc::space())
                .append(theme.operator(&":"))
                .append(Doc::space())
                .append(ty.pretty_in(program, theme))
                .append(theme.operator(&")")),
        }
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        self.span
    }
}
