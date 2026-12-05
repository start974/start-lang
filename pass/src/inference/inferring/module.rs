//! `Infer` on a module: its definitions inferred in the order of the dependency graph.

use super::expression::type_of;
use crate::inference::Infer;
use crate::inference::env::Env;
use crate::inference::error::Error;
use diagnostic::Partial;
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
