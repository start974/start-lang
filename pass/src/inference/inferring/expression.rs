//! `Infer` on an expression, and the type of an inferred expression.

use crate::inference::Infer;
use crate::inference::env::Env;
use crate::inference::error::Error;
use diagnostic::Partial;
use ir::kir;

// ============================================================================
// Expression
// ============================================================================

/// the numbers of the expression typed: a `e : T` gives `T` to `e` (backward),
/// and keeps its own type when it is itself written for another (forward); a
/// use, a type and an error give themselves
impl Infer for kir::Expression {
    type Ty = kir::Type;

    fn infer(self, env: &Env) -> Partial<kir::Expression, Error> {
        match self {
            kir::Expression::Literal(c) => c.infer(env).map(kir::Expression::literal),
            kir::Expression::Typed { expr, ty } => expr
                .infer_as(ty.clone(), env)
                .map(|expr| kir::Expression::typed(expr, ty)),
            expr @ (kir::Expression::Variable(_) | kir::Expression::Error(_)) => Partial::ok(expr),
        }
    }

    fn infer_as(self, expected: kir::Type, env: &Env) -> Partial<kir::Expression, Error> {
        let expected = match &expected {
            kir::Type::Builtin(builtin) => Some(builtin.value),
            kir::Type::Variable(var) => env.ty(var.value),
            kir::Type::Error(_) => None,
        };
        match (self, expected) {
            // a built-in type: the number takes it if it is of its kind
            (kir::Expression::Literal(c), Some(ty)) => {
                c.infer_as(ty, env).map(kir::Expression::literal)
            }
            (expr, _) => expr.infer(env),
        }
    }
}

// ============================================================================
// Type of an expression
// ============================================================================

/// the type of the inferred expression, at its span: none if it cannot be
/// found; a variable has the type of its definition, as written there
pub(super) fn type_of(expr: &kir::Expression, env: &Env) -> Option<kir::Type> {
    match expr {
        kir::Expression::Literal(c) => Some(kir::Type::builtin(kir::Node {
            value: c.value.ty()?,
            span: c.span,
        })),
        kir::Expression::Variable(var) => env.expr(var.value).cloned(),
        kir::Expression::Typed { ty, .. } => Some(ty.clone()),
        kir::Expression::Error(_) => None,
    }
}
