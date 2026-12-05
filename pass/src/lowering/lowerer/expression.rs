//! `Lowering` of an expression, a literal and a pattern.

use super::ty::ty;
use crate::lowering::error::{DecimalOutOfRange, OutOfRange};
use crate::lowering::{Error, Lowering};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::location::Span;
use ir::sir::Node;
use ir::token::Token;
use ir::{kir, pir, sir};
use num_bigint::BigInt;

// ============================================================================
// Pattern
// ============================================================================

/// the name it defines, with its span
impl Lowering for pir::Pattern {
    type Output = sir::Pattern;

    fn lower(&self) -> Partial<sir::Pattern, Error> {
        Partial::ok(pattern(self))
    }
}

pub(super) fn pattern(pattern: &pir::Pattern) -> sir::Pattern {
    match pattern {
        pir::Pattern::Variable(var) => sir::Pattern::Variable(Node::from(var).map(String::from)),
    }
}

// ============================================================================
// Literal
// ============================================================================

/// its value, with its span
impl Lowering for Token<pir::Literal> {
    type Output = sir::Node<sir::Literal>;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(Node::from(self).map(|literal| match literal {
            pir::Literal::Bool(b) => sir::Literal::from(b),
            pir::Literal::Number(n) => sir::Literal::from(n),
            pir::Literal::Decimal(d) => sir::Literal::from(d),
            pir::Literal::Character(c) => sir::Literal::from(c),
        }))
    }
}

/// the error (002) if `value` does not fit the type of its suffix `ty`; the
/// number itself is kept
fn check(value: &BigInt, ty: Option<Integer>, span: Span) -> Partial<(), Error> {
    match ty {
        Some(ty) if !ty.holds(value) => {
            Partial::err(Error::OutOfRange(OutOfRange::new(value.clone(), ty, span)))
        }
        _ => Partial::ok(()),
    }
}

/// `node`, a number checked against its suffix
fn checked(node: Node<sir::Literal>) -> Partial<Node<sir::Literal>, Error> {
    match &node.value {
        sir::Literal::Number(sir::Number { value, suffix }) => {
            check(&BigInt::from(value.clone()), *suffix, node.span).map(|()| node)
        }
        sir::Literal::Decimal(sir::Decimal {
            value,
            suffix: Some(ty),
        }) if kir::Literal::decimal(value, *ty).is_none() => Partial::err(
            Error::DecimalOutOfRange(DecimalOutOfRange::new(value.clone(), *ty, node.span)),
        )
        .map(|()| node),
        sir::Literal::Bool(_) | sir::Literal::Decimal(_) | sir::Literal::Character(_) => {
            Partial::ok(node)
        }
    }
}

// ============================================================================
// Expression
// ============================================================================

/// the parentheses dropped, a use of a name not resolved
impl Lowering for pir::Expression {
    type Output = sir::Expression;

    fn lower(&self) -> Partial<sir::Expression, Error> {
        match self {
            pir::Expression::Variable(var) => {
                Partial::ok(sir::Expression::Variable(Node::from(var).map(String::from)))
            }
            pir::Expression::Literal(c) => {
                c.lower().and_then(checked).map(sir::Expression::Literal)
            }
            pir::Expression::Paren(paren) => paren.inner.lower(),
            pir::Expression::Typed { expr, ty: t, .. } => {
                expr.lower().map(|inner| sir::Expression::Typed {
                    expr: Box::new(inner),
                    ty: ty(t),
                })
            }
        }
    }
}
