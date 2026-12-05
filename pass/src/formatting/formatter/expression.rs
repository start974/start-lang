//! The formatting of the expressions: the useless parentheses removed, the numbers in their base.

use super::number::number;
use crate::formatting::Formatting;
use ir::builtin::Integer;
use ir::pir::expression::parenthesis::Paren;
use ir::pir::{Expression, Literal, Pattern, Type};
use ir::token::Number;

// ============================================================================
// Pattern
// ============================================================================

impl Formatting for Pattern {
    fn format(self) -> Self {
        match self {
            Pattern::Variable(var) => Pattern::Variable(var.format()),
        }
    }
}

// ============================================================================
// Type (of an expression)
// ============================================================================

impl Formatting for Type {
    fn format(self) -> Self {
        match self {
            Type::Builtin(builtin) => Type::Builtin(builtin.format()),
            Type::Variable(var) => Type::Variable(var.format()),
        }
    }
}

// ============================================================================
// Expression
// ============================================================================

/// the useless parentheses removed, inside out
impl Formatting for Expression {
    fn format(self) -> Self {
        match self {
            Expression::Variable(var) => Expression::Variable(var.format()),
            Expression::Literal(literal) => Expression::Literal(literal.format()),
            Expression::Paren(paren) => parenthesized(paren, false),
            Expression::Typed { expr, colon, ty } => Expression::Typed {
                // a typed expression keeps its parentheses here: `(e : A) : B`
                expr: Box::new(match *expr {
                    Expression::Paren(paren) => parenthesized(paren, true),
                    expr @ (Expression::Variable(_)
                    | Expression::Literal(_)
                    | Expression::Typed { .. }) => expr.format(),
                }),
                colon: colon.format(),
                ty: ty.format(),
            },
        }
    }
}

/// `paren` with its content formatted, kept if a comment is written before one
/// of them or if `typed_kept` and its content is a typed expression; its
/// content alone otherwise
fn parenthesized(paren: Paren<Box<Expression>>, typed_kept: bool) -> Expression {
    let inner = paren.inner.format();
    let needed = typed_kept && matches!(inner, Expression::Typed { .. });
    if needed || paren.l_paren.has_comment() || paren.r_paren.has_comment() {
        Expression::Paren(Paren {
            l_paren: paren.l_paren.format(),
            inner: Box::new(inner),
            r_paren: paren.r_paren.format(),
        })
    } else {
        inner
    }
}

// ============================================================================
// Literal
// ============================================================================

/// a number in its base, grouped again
impl Formatting for Literal {
    fn format(self) -> Self {
        match self {
            Literal::Number(n) => {
                let suffix = n.suffix.map_or("", Integer::source_name);
                let digits = &n.text[..n.text.len() - suffix.len()];
                Literal::Number(Number {
                    text: number(digits) + suffix,
                    ..n
                })
            }
            literal @ (Literal::Bool(_) | Literal::Decimal(_) | Literal::Character(_)) => literal,
        }
    }
}
