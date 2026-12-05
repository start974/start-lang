//! The type checking of a module: its definitions, then its commands.

use super::definition::{definition, main, type_def};
use crate::type_checking::env::Env;
use crate::type_checking::{Result, TypeChecking};
use diagnostic::{ResultErrors as _, all};
use ir::kir::{self, Documented as _};
use ir::tir;
use std::collections::HashMap;

// ============================================================================
// Module
// ============================================================================

/// the `tir` of `kir`: its definitions `types` and `exprs`, checked, in the
/// order of their ids; its commands as in `kir`
pub(super) fn module(
    kir: &kir::Module,
    types: Vec<tir::TypeDef>,
    exprs: Vec<tir::ExprDef>,
) -> Result<tir::Module> {
    let mut types: HashMap<_, _> = types.into_iter().map(|def| (def.id(), def)).collect();
    let mut exprs: HashMap<_, _> = exprs.into_iter().map(|def| (def.id(), def)).collect();
    let mut module = tir::Module::new(kir.id(), kir.source().clone()).with_doc(kir.doc().clone());
    for def in kir.exprs() {
        let def = exprs.remove(&def.id());
        module.expr(def.expect("every definition checked"));
    }
    for def in kir.types() {
        let def = types.remove(&def.id());
        module.ty(def.expect("every definition checked"));
    }
    for cmd in kir.commands().iter().filter_map(command) {
        module.command(cmd);
    }
    if let Some(id) = kir.main() {
        main(&module[id])?;
        module = module.with_main(id);
    }
    Ok(module)
}

/// the command of `tir` for `cmd`; none for one left out (already
/// reported)
pub(super) fn command(cmd: &kir::Command) -> Option<tir::Command> {
    Some(match cmd.kind() {
        kir::CommandKind::DefineType(id) => tir::Command::DefineType(*id),
        kir::CommandKind::DefineExpr(id) => tir::Command::DefineExpr(*id),
        kir::CommandKind::Eval(id) => tir::Command::Eval(*id),
        kir::CommandKind::TypeOf(id) => tir::Command::TypeOf(*id),
        kir::CommandKind::HelpType(var) => tir::Command::HelpType(var.clone()),
        kir::CommandKind::HelpExpr(var) => tir::Command::HelpExpr(var.clone()),
        kir::CommandKind::LeftOut(_) => return None,
    })
}

/// the module checked: its definitions in the order of the dependency
/// graph, each one declared in a sub env of `env` after its uses; every
/// error, or the module. `self` has no error of the resolution: a node it
/// could not build (already reported) gives no error here, its definition
/// would be missing from the module (a bug of the caller)
impl TypeChecking for &kir::Module {
    type Output = tir::Module;

    fn type_check(self, env: &Env) -> Result<tir::Module> {
        // in the order of the ids, each definition after the ones it uses
        // (the resolution): the types, which use types only, then the
        // expressions
        let (types, exprs) = env.sub(|env| {
            let types: Vec<_> = self.types().iter().map(|def| type_def(def, env)).collect();
            let exprs: Vec<_> = (self.exprs().iter())
                .map(|def| definition(def, env))
                .collect();
            (types, exprs)
        });
        let (types, exprs) = all(types).zip(all(exprs))?;
        module(self, types, exprs)
    }
}
