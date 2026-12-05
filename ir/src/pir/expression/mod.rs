//! The expressions of `pir`: a variable, a literal, a parenthesis, and its `:` type.

use crate::location::{Span, Spanned};
use crate::pir::printer::Pretty;
use crate::pir::{ExpressionName, Literal, Type};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDocumentation,
    AnnotateExpressionVariable, AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use parenthesis::Paren;
use pretty::RcDoc;

pub mod literal;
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
    Variable(Token<ExpressionName>),

    /// literal, with its token
    Literal(Token<Literal>),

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
            Expression::Literal(literal) => literal.span(),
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
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(":").annotate_symbol()
    }
}

impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Expression::Variable(var) => var.pretty(b),
            Expression::Literal(literal) => literal.pretty(b),
            Expression::Paren(paren) => paren
                .l_paren
                .pretty(b)
                .append(paren.inner.pretty(b))
                // a comment before `)` is apart from what precedes it
                .append(if paren.r_paren.has_comment() {
                    Builder::space()
                } else {
                    Builder::nil()
                })
                .append(paren.r_paren.pretty(b)),
            Expression::Typed { expr, colon, ty } => expr
                .pretty(b)
                .append(Builder::space())
                .append(colon.pretty(b))
                .append(Builder::space())
                .append(ty.pretty(b))
                .group(),
        }
    }
}
