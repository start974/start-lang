use crate::location::{Span, Spanned};
use crate::pir::{Constant, Type, Variable};
use crate::token::Token;
use parenthesis::Paren;

pub mod constant;
pub mod definition;
pub mod parenthesis;
pub mod pattern;

// ============================================================================
// Colon
// ============================================================================
#[derive(Debug, Clone)]
pub struct Colon;

// ============================================================================
// Expression
// ============================================================================

/// expression; the parser decides what may appear where, the precedence is
/// only used to print it back
#[derive(Debug, Clone)]
pub enum Expression {
    /// variable
    Variable(Variable),

    /// constant
    Constant(Constant),

    /// parenthesized expression
    Paren(Paren<Box<Expression>>),

    /// expression restricted to a type: `e : ty`
    Typed {
        expr: Box<Expression>,
        colon: Token<Colon>,
        ty: Type,
    },
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var) => var.span(),
            Expression::Constant(constant) => constant.span(),
            Expression::Paren(paren) => paren.span(),
            Expression::Typed { expr, ty, .. } => expr.span() + ty.span(),
        }
    }
}
