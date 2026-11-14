//! `TypeChecking` on the nodes of the kir: a module checks its definitions
//! in the order of the dependency graph; a definition its body against its
//! type; an expression gives its type; a type is unfolded.

use super::env::Env;
use super::{Result, TypeChecking, error};
use errors::{Errors, Message, ResultErrors as _, all};
use ir::kir::{self, Documented as _};
use ir::location::Spanned as _;
use ir::tir::{self, Typed as _};
use std::collections::HashMap;

/// no error: already reported (by the resolution, or on the definition
/// whose type is missing)
fn reported() -> Errors {
    std::iter::empty().collect()
}

/// `expr` restricted to `ty`; a mismatch is reported on `expr`, the thing
/// to change
fn restrict(expr: tir::Expression, ty: &tir::Type) -> Result<tir::Expression> {
    if expr.ty() == ty {
        Ok(expr)
    } else {
        Err(error::unexpected_type(ty, expr.ty(), expr.span()).into())
    }
}

/// `errs`, the errors of a definition: its command is left out
fn left_out(errs: Errors) -> Errors {
    errs.into_iter()
        .map(|err| err.with_recovery(Message::text("the command is left out")))
        .collect()
}

/// the type definition `def` declared in `env`, unfolded; none if it cannot
/// be (already reported)
fn declare_type(def: &kir::TypeDef, env: &mut Env) {
    if let Some(ty) = def.ty().and_then(|ty| ty.type_check(env).ok()) {
        env.declare_type(def.id(), ty);
    }
}

/// the expression definition `def` declared in `env` with its type, from
/// the inference, even if its body fails: no error on its uses; then its
/// body checked, none without body (left out, already reported)
fn definition(def: &kir::ExprDef, env: &mut Env) -> Option<Result<tir::ExprDef>> {
    if let Some(ty) = def.ty().and_then(|ty| ty.type_check(env).ok()) {
        env.declare_expr(def.id(), ty);
    }
    def.body()?;
    Some(def.type_check(env).map_err(left_out))
}

/// the `tir` of `kir`: its definitions `exprs`, checked, in the order of
/// their ids; its types and commands as in `kir`
fn module(kir: &kir::Module, exprs: Vec<tir::ExprDef>) -> tir::Module {
    let mut exprs: HashMap<_, _> = exprs.into_iter().map(|def| (def.id(), def)).collect();
    let mut module = tir::Module::new(kir.id())
        .with_source(kir.source().clone())
        .with_doc(kir.doc().clone());
    for def in kir.exprs() {
        let def = exprs.remove(&def.id());
        module.expr(def.expect("every definition checked"));
    }
    for def in kir.types() {
        module.ty(def.clone());
    }
    for cmd in kir.commands() {
        module.command(cmd.clone());
    }
    module
}

/// the module checked: its definitions in the order of the dependency
/// graph, each one declared in a sub env of `env` after its uses; every
/// error, or the module
impl TypeChecking for &kir::Module {
    type Output = Result<tir::Module>;

    fn type_check(self, env: &Env) -> Result<tir::Module> {
        let order = self.order().expect("a cycle is an error of the resolution");
        let checked = env.sub(|env| {
            let checked = order.into_iter().filter_map(|def| match def {
                kir::DefId::Type(id) => {
                    declare_type(&self[id], env);
                    None
                }
                kir::DefId::Expr(id) => definition(&self[id], env),
            });
            checked.collect::<Vec<_>>()
        });
        Ok(module(self, all(checked)?))
    }
}

/// its body checked, restricted to its type
impl TypeChecking for &kir::ExprDef {
    type Output = Result<tir::ExprDef>;

    fn type_check(self, env: &Env) -> Result<tir::ExprDef> {
        let body = (self.body().expect("a definition with a body")).type_check(env)?;
        let ty = env.expr(self.id()).cloned().ok_or_else(reported)?;
        let body = restrict(body, &ty)?;
        let def = tir::ExprDef::new(self.id(), body)
            .with_name(self.name_node().clone())
            .with_span(self.span())
            .with_doc(self.doc().clone());
        Ok(def)
    }
}

/// the expression with its type: a variable has the type of its definition
impl TypeChecking for &kir::Expression {
    type Output = Result<tir::Expression>;

    fn type_check(self, env: &Env) -> Result<tir::Expression> {
        match self.kind() {
            kir::ExpressionKind::Constant(c) => Ok(tir::Expression::Constant(c.clone())),
            kir::ExpressionKind::Variable(var) => {
                let ty = env.expr(var.value).cloned().ok_or_else(reported)?;
                Ok(tir::Expression::Variable(var.clone(), ty))
            }
            kir::ExpressionKind::Typed { expr, ty } => {
                let (expr, ty) = expr.type_check(env).zip(ty.type_check(env))?;
                restrict(expr, &ty)
            }
            kir::ExpressionKind::Error(_) => Err(reported()),
        }
    }
}

/// the type unfolded: a use of a type definition is the type it stands for
impl TypeChecking for &kir::Type {
    type Output = Result<tir::Type>;

    fn type_check(self, env: &Env) -> Result<tir::Type> {
        match self.kind() {
            kir::TypeKind::Builtin(builtin) => Ok(tir::Type::Builtin(builtin.value)),
            kir::TypeKind::Variable(var) => env.ty(var.value).cloned().ok_or_else(reported),
            kir::TypeKind::Error(_) => Err(reported()),
        }
    }
}
