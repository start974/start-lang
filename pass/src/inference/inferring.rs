//! `Infer` on the nodes of the kir: a module infers its definitions in
//! the order of the dependency graph; a definition without a written type
//! gets the type of its body, which has the type of its numbers inferred; an
//! expression gives itself inferred.

use super::Infer;
use super::env::Env;
use super::error::{DecimalOutOfRange, Error, NumberOutOfRange};
use diagnostic::{OrError as _, Partial};
use ir::builtin::{Float, Integer, Signed, Type as BuiltinType};
use ir::kir::{self, ExprStore as _};

// ============================================================================
// Module
// ============================================================================

/// the module, every definition of it typed where its body gives the type,
/// the numbers of these bodies typed; its definitions are declared in a sub
/// env of `env`, left unchanged; the errors of the bodies that have no type
/// to find
impl Infer for kir::Module {
    type Ty = ();

    fn infer_as(self, (): (), env: &Env) -> Partial<kir::Module, Error> {
        self.infer(env)
    }

    fn infer(mut self, env: &Env) -> Partial<kir::Module, Error> {
        let mut env = env.sub();
        let mut errors = Vec::new();
        for def in self.types() {
            env.declare_type(def.id(), def.ty());
        }
        // in the order of the ids: each definition after the ones it uses
        // (the resolution); with a cycle (its error), a use of a later one
        // has no type
        for item in 0..self.exprs().len() {
            let id = self.exprs()[item].id();
            // a written type is the one its body is inferred for
            let written = self[id].ty().cloned();
            let body = self[id].body().clone();
            let (body, errs): (_, Vec<_>) = match &written {
                Some(ty) => body.infer_as(ty.clone(), &env),
                None => body.infer(&env),
            }
            .into();
            errors.extend(errs);
            match written {
                Some(ty) => env.declare(id, ty),
                // no type for a body with an error
                None => {
                    if let Some(ty) = type_of(&body, &env) {
                        env.declare(id, ty.clone());
                        self.type_expr(id, ty);
                    }
                }
            }
            self.redefine_expr(id, body);
        }
        Partial::ok(self).with_errors(errors)
    }
}

// ============================================================================
// Number
// ============================================================================

/// the type of an integer written without a suffix nor a type
const INTEGER: Integer = Integer::Signed(Signed::I32);

// ============================================================================
// Decimal
// ============================================================================

/// the type of a decimal number written without a suffix nor a type
const DECIMAL: Float = Float::F32;

// ============================================================================
// Constant
// ============================================================================

/// a constant, its number typed: forward, an integer is `i32` and a decimal
/// number `f32` (the error if it does not fit); backward, it takes the type
/// written for it if it is of its kind, an integer type for an integer, a
/// floating-point type for a decimal number (the error if it does not fit),
/// another type is not for it to take: it is typed forward, the mismatch is
/// for the checking; either way a number with an error stays without type; the
/// other constants give themselves
impl Infer for kir::Node<kir::Constant> {
    type Ty = BuiltinType;

    fn infer(self, env: &Env) -> Partial<Self, Error> {
        match &self.value {
            kir::Constant::Number(_) => self.infer_as(INTEGER.into(), env),
            kir::Constant::Decimal(_) => self.infer_as(DECIMAL.into(), env),
            kir::Constant::Bool(_)
            | kir::Constant::Character(_)
            | kir::Constant::I8(_)
            | kir::Constant::I16(_)
            | kir::Constant::I32(_)
            | kir::Constant::I64(_)
            | kir::Constant::I128(_)
            | kir::Constant::Isize(_)
            | kir::Constant::U8(_)
            | kir::Constant::U16(_)
            | kir::Constant::U32(_)
            | kir::Constant::U64(_)
            | kir::Constant::U128(_)
            | kir::Constant::Usize(_)
            | kir::Constant::F32(_)
            | kir::Constant::F64(_) => Partial::ok(self),
        }
    }

    fn infer_as(self, expected: BuiltinType, env: &Env) -> Partial<Self, Error> {
        let span = self.span;
        let typed = |value| kir::Node { value, span };
        match (&self.value, expected) {
            // the error if it does not fit (002)
            (kir::Constant::Number(value), BuiltinType::Integer(ty)) => {
                kir::Constant::number(value, ty).map(typed).or_error(|| {
                    (
                        self.clone(),
                        NumberOutOfRange {
                            span,
                            value: value.clone(),
                            ty,
                        }
                        .into(),
                    )
                })
            }
            // the error if it is infinite in the type (003)
            (kir::Constant::Decimal(value), BuiltinType::Float(ty)) => {
                kir::Constant::decimal(value, ty).map(typed).or_error(|| {
                    (
                        self.clone(),
                        DecimalOutOfRange {
                            span,
                            value: value.clone(),
                            ty,
                        }
                        .into(),
                    )
                })
            }
            // not a type for it: typed forward
            _ => self.infer(env),
        }
    }
}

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
            kir::Expression::Constant(c) => c.infer(env).map(kir::Expression::constant),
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
            (kir::Expression::Constant(c), Some(ty)) => {
                c.infer_as(ty, env).map(kir::Expression::constant)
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
fn type_of(expr: &kir::Expression, env: &Env) -> Option<kir::Type> {
    match expr {
        kir::Expression::Constant(c) => Some(kir::Type::builtin(kir::Node {
            value: c.value.ty()?,
            span: c.span,
        })),
        kir::Expression::Variable(var) => env.expr(var.value).cloned(),
        kir::Expression::Typed { ty, .. } => Some(ty.clone()),
        kir::Expression::Error(_) => None,
    }
}
