//! The expressions of `sir`: a literal, a use of a name, an expression with its type.

use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateExpressionVariable,
    AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Literal, Node, Type};
use pretty::RcDoc;

pub mod literal;
pub mod pattern;

// ============================================================================
// Expression
// ============================================================================

/// an expression: its span is the one of its node, or of what it is made of
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// use of a name, not resolved
    Variable(Node<String>),

    Literal(Node<Literal>),

    /// `(expr : ty)`
    Typed {
        expr: Box<Expression>,
        ty: Type,
    },
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var) => var.span(),
            Expression::Literal(literal) => literal.span(),
            Expression::Typed { expr, ty } => expr.span() + ty.span(),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// `e : T` between parentheses: `sir` keeps no parentheses, they are put back
impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Expression::Variable(var) => {
                RcDoc::text(var.value.as_str()).annotate_expression_variable()
            }
            Expression::Literal(c) => c.value.pretty(b),
            Expression::Typed { expr, ty } => RcDoc::text("(")
                .annotate_symbol()
                .append(expr.pretty(b))
                .append(Builder::space())
                .append(RcDoc::text(":").annotate_symbol())
                .append(Builder::space())
                .append(ty.pretty(b))
                .append(RcDoc::text(")").annotate_symbol()),
        }
    }
}
