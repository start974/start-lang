use crate::location::{Span, Spanned};
use crate::sir::{Constant, Node, Type};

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
