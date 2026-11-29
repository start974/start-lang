//! `Infer` on the nodes of the kir: a module infers its definitions in
//! the order of the dependency graph; a definition without a written type
//! gets the type of its body, which has the type of its numbers inferred; an
//! expression gives itself inferred.

use super::Infer;
use super::env::Env;
use super::error::{Error, OutOfRange};
use diagnostic::Partial;
use ir::builtin::{Integer, Type as BuiltinType};
use ir::kir::{self, ExprStore as _};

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

/// a constant, its number typed: forward, it has the smallest type that holds
/// it (the error if no type does); backward, it takes the integer type written
/// for it (the error if it does not fit); either way a number with an error
/// stays without type; the other constants give themselves
impl Infer for kir::Node<kir::Constant> {
    type Ty = Integer;

    fn infer(self, env: &Env) -> Partial<Self, Error> {
        let kir::Constant::Number(number) = &self.value else {
            return Partial::ok(self);
        };
        match Integer::smallest(number) {
            Some(ty) => self.infer_as(ty, env),
            None => {
                let error = OutOfRange::new(number.clone(), None, self.span);
                Partial::ok(self).with_error(error.into())
            }
        }
    }

    fn infer_as(self, expected: Integer, _env: &Env) -> Partial<Self, Error> {
        let kir::Constant::Number(number) = &self.value else {
            return Partial::ok(self);
        };
        match kir::Constant::number(number, expected) {
            Some(value) => Partial::ok(kir::Node {
                value,
                span: self.span,
            }),
            None => {
                let error = OutOfRange::new(number.clone(), Some(expected), self.span);
                Partial::ok(self).with_error(error.into())
            }
        }
    }
}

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
            expr => Partial::ok(expr),
        }
    }

    fn infer_as(self, expected: kir::Type, env: &Env) -> Partial<kir::Expression, Error> {
        let expected = match expected.kind() {
            kir::TypeKind::Builtin(builtin) => Some(builtin.value),
            kir::TypeKind::Variable(var) => env.ty(var.value),
            kir::TypeKind::Error(_) => None,
        };
        match (self, expected) {
            // the type is an integer: the number takes it; another type is not
            // for a number to take
            (kir::Expression::Constant(c), Some(BuiltinType::Integer(ty))) => {
                c.infer_as(ty, env).map(kir::Expression::constant)
            }
            (expr, _) => expr.infer(env),
        }
    }
}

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
