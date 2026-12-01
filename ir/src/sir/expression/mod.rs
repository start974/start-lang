use crate::location::{Span, Spanned};
use crate::printer::DocBuilder;
use crate::sir::printer::{Ann, Builder as _, Pretty};
use crate::sir::{Constant, Node, Type};
use pretty::RcDoc;

pub mod constant;
pub mod definition;
pub mod pattern;

// ============================================================================
// Expression
// ============================================================================

/// an expression: its span is the one of its node, or of what it is made of
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// use of a name, not resolved
    Variable(Node<String>),

    Constant(Node<Constant>),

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
            Expression::Constant(constant) => constant.span(),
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
    Builder: DocBuilder<Ann>,
{
    type Ann = Ann;

    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Expression::Variable(var) => Builder::expression_variable(var.value.as_str()),
            Expression::Constant(c) => c.value.pretty(b),
            Expression::Typed { expr, ty } => Builder::operator("(")
                .append(expr.pretty(b))
                .append(Builder::space())
                .append(Builder::operator(":"))
                .append(Builder::space())
                .append(ty.pretty(b))
                .append(Builder::operator(")")),
        }
    }
}
