use crate::location::{Span, Spanned};
use crate::sir::{Constant, Node, Type};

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

    Constant(Node<Constant>),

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

impl Spanned for Expression {
    fn span(&self) -> Span {
        self.span
    }
}
