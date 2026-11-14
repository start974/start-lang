//! `Inference` on the nodes of the kir: a module infers its definitions in
//! the order of the dependency graph; a definition has its written type, or
//! else the type of its body; an expression the type it gives.

use super::Inference;
use super::env::Env;
use ir::kir::{self, ExprStore as _};
use ir::location::Spanned as _;

/// the module, every definition of it typed where its body gives the type
impl Inference for kir::Module {
    type Output = kir::Module;

    fn infer(mut self, env: &mut Env) -> kir::Module {
        // shortcut: a cycle (an error of the resolution) leaves every type
        // empty, infer the definitions out of it once a module with errors
        // reaches the inference
        let Ok(order) = self.order() else {
            return self;
        };
        for def in order {
            if let kir::DefId::Expr(id) = def
                && self[id].ty().is_none()
                && let Some(ty) = self[id].infer(env)
            {
                self.type_expr(id, ty);
            }
        }
        self
    }
}

/// its written type, or else the type of its body, none if it cannot be
/// found; `env` learns it
impl Inference for &kir::ExprDef {
    type Output = Option<kir::Type>;

    fn infer(self, env: &mut Env) -> Option<kir::Type> {
        let ty = (self.ty().cloned()).or_else(|| self.body()?.infer(env))?;
        env.set_expr(self.id(), ty.clone());
        Some(ty)
    }
}

/// the type of the expression, none if it cannot be found; a variable has
/// the type of its definition, as written there (its span too)
impl Inference for &kir::Expression {
    type Output = Option<kir::Type>;

    fn infer(self, env: &mut Env) -> Option<kir::Type> {
        match self.kind() {
            kir::ExpressionKind::Constant(c) => Some(kir::Type::builtin(kir::Node {
                value: c.ty(),
                span: c.span(),
            })),
            kir::ExpressionKind::Variable(var) => env.expr(var.value).cloned(),
            kir::ExpressionKind::Typed { ty, .. } => Some(ty.clone()),
            kir::ExpressionKind::Error(_) => None,
        }
    }
}
