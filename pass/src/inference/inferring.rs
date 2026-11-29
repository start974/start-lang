//! `Inferring` on the nodes of the kir: a module infers its definitions in
//! the order of the dependency graph; a definition without a written type
//! gets the type of its body, which has the type of its numbers inferred; an
//! expression gives itself inferred.

use super::Inferring;
use super::env::Env;
use super::error::{Error, OutOfRange};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::kir::{self, ExprStore as _};

/// the module, every definition of it typed where its body gives the type,
/// the numbers of these bodies typed; its definitions are declared in a sub
/// env of `env`, left unchanged; the errors of the bodies that have no type
/// to find
impl Inferring for kir::Module {
    fn infer(mut self, env: &Env) -> Partial<kir::Module, Error> {
        let mut env = env.sub();
        let mut errors = Vec::new();
        // in the order of the ids: each definition after the ones it uses
        // (the resolution); with a cycle (its error), a use of a later one
        // has no type
        for item in 0..self.exprs().len() {
            let id = self.exprs()[item].id();
            // a written type is kept, its body is checked against it
            if let Some(ty) = self[id].ty() {
                env.declare(id, ty.clone());
                continue;
            }
            let (body, errs): (_, Vec<_>) = self[id].body().clone().infer(&env).into();
            errors.extend(errs);
            // no type for a body with an error
            if let Some(ty) = type_of(&body, &env) {
                env.declare(id, ty.clone());
                self.type_expr(id, ty);
            }
            self.redefine_expr(id, body);
        }
        Partial::ok(self).with_errors(errors)
    }
}

/// the constant, a number typed by its suffix, else by the smallest type that
/// holds it; a number no type holds has none, and the error
impl Inferring for kir::Node<kir::Constant> {
    fn infer(self, _env: &Env) -> Partial<kir::Node<kir::Constant>, Error> {
        let kir::Constant::Number(n) = &self.value else {
            return Partial::ok(self);
        };
        let value = match Integer::smallest(n) {
            Some(Integer::Signed(ty)) => kir::Constant::signed(n, ty),
            Some(Integer::Unsigned(ty)) => {
                kir::Constant::unsigned(&n.to_biguint().expect("not negative"), ty)
            }
            None => {
                let error = OutOfRange::new(n.clone(), self.span);
                return Partial::ok(self).with_error(error.into());
            }
        };
        Partial::ok(kir::Node {
            value,
            span: self.span,
        })
    }
}

/// the expression, the numbers of it typed: a use, a type and an error give
/// themselves (the type written to a number is the one it takes)
impl Inferring for kir::Expression {
    fn infer(self, env: &Env) -> Partial<kir::Expression, Error> {
        match self {
            kir::Expression::Constant(c) => c.infer(env).map(kir::Expression::constant),
            _ => Partial::ok(self),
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
