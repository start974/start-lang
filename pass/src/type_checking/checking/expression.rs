//! The type checking of an expression and of a literal.

use crate::type_checking::env::Env;
use crate::type_checking::error::Error;
use crate::type_checking::{Result, TypeChecking, error};
use ir::kir::{self};
use ir::location::Spanned as _;
use ir::tir::{self, TypeEnv as _, Typed as _};

// ============================================================================
// Restriction
// ============================================================================

/// no error: already reported (by the resolution, or on the definition
/// whose type is missing)
pub(super) fn reported() -> Vec<Error> {
    Vec::new()
}

/// `expr` restricted to `ty`, unfolded in `env`; a mismatch is reported on
/// `expr`, the thing to change
pub(super) fn restrict(expr: tir::Expression, ty: tir::Type, env: &Env) -> Result<tir::Expression> {
    if env.compatible(&ty, &expr.ty()) {
        return Ok(expr);
    }
    Err(vec![error::unexpected_type(&ty, &expr.ty(), expr.span())])
}

// ============================================================================
// Literal
// ============================================================================

/// the literal with its type: a number has its own (the suffix, or the type
/// the inference gave); one without is a bug of the caller: the inference comes
/// before the type checking, and its errors stop it
impl TypeChecking for &kir::Node<kir::Literal> {
    type Output = tir::Node<tir::Literal>;

    fn type_check(self, _env: &Env) -> Result<tir::Node<tir::Literal>> {
        use kir::Literal as K;
        use tir::Literal as T;
        let value = match &self.value {
            K::Number(_) | K::Decimal(_) => {
                panic!("a number is typed by the inference, which comes before the type checking")
            }
            K::Bool(b) => T::Bool(*b),
            K::Character(c) => T::Character(*c),
            K::I8(n) => T::I8(*n),
            K::I16(n) => T::I16(*n),
            K::I32(n) => T::I32(*n),
            K::I64(n) => T::I64(*n),
            K::I128(n) => T::I128(n.clone()),
            K::Isize(n) => T::Isize(*n),
            K::U8(n) => T::U8(*n),
            K::U16(n) => T::U16(*n),
            K::U32(n) => T::U32(*n),
            K::U64(n) => T::U64(*n),
            K::U128(n) => T::U128(n.clone()),
            K::Usize(n) => T::Usize(*n),
            K::F32(n) => T::F32(*n),
            K::F64(n) => T::F64(*n),
        };
        Ok(tir::Node {
            value,
            span: self.span,
        })
    }
}

// ============================================================================
// Expression
// ============================================================================

/// the expression with its type: a variable has the type of its definition,
/// a number the smallest type that holds it
impl TypeChecking for &kir::Expression {
    type Output = tir::Expression;

    fn type_check(self, env: &Env) -> Result<tir::Expression> {
        match self {
            kir::Expression::Literal(c) => c.type_check(env).map(tir::Expression::Literal),
            kir::Expression::Variable(var) => {
                let ty = env.expr(var.value).cloned().ok_or_else(reported)?;
                Ok(tir::Expression::Variable(var.clone(), ty))
            }
            kir::Expression::Typed { expr, ty } => {
                let ty = ty.type_check(env)?;
                let ty = env.unfold(&ty);
                restrict(expr.type_check(env)?, ty, env)
            }
            kir::Expression::Error(_) => Err(reported()),
        }
    }
}
