use crate::location::{Span, Spanned};
use crate::pir::printer::{Ann, Pretty, name, node, operator};
use crate::pir::{Constant, Type, Variable};
use crate::printer::DocBuilder;
use crate::token::Token;
use parenthesis::Paren;
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Colon
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        operator(":")
    }
}

impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Expression::Variable(var) => name(var, Ann::ExpressionVariable),
            Expression::Constant(constant) => constant.pretty(b),
            Expression::Paren(paren) => node(b, &paren.l_paren)
                .append(paren.inner.pretty(b))
                .append(node(b, &paren.r_paren)),
            Expression::Typed { expr, colon, ty } => expr
                .pretty(b)
                .append(Builder::space())
                .append(node(b, colon))
                .append(Builder::space())
                .append(ty.pretty(b))
                .group(),
        }
    }
}
