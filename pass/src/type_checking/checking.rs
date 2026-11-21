//! `TypeChecking` on the nodes of the kir: a module checks its definitions
//! in the order of the dependency graph; a definition is given its type if
//! its body is compatible; an expression gets its type; a type is kept as
//! given, without error, unfolded by the env.

use super::env::Env;
use super::error::{Error, LeftOut as _};
use super::{Result, TypeChecking, error};
use diagnostic::{ResultErrors as _, all};
use ir::builtin::{BuiltinType, UInt};
use ir::kir::{self, Documented as _, Named as _};
use ir::location::{Spanned as _, SpannedSet as _};
use ir::tir::{self, TypeEnv as _, Typed as _};
use std::collections::HashMap;

/// no error: already reported (by the resolution, or on the definition
/// whose type is missing)
fn reported() -> Vec<Error> {
    Vec::new()
}

/// `expr` restricted to `ty`, unfolded in `env`; a mismatch is reported on
/// `expr`, the thing to change
fn restrict(expr: tir::Expression, ty: tir::Type, env: &Env) -> Result<tir::Expression> {
    if env.compatible(&ty, &expr.ty()) {
        return Ok(expr);
    }
    Err(vec![error::unexpected_type(&ty, &expr.ty(), expr.span())])
}

/// `errs`, the errors of a definition: its command is left out
fn left_out(errs: Vec<Error>) -> Vec<Error> {
    errs.into_iter().map(Error::left_out).collect()
}

/// the type definition `def`, declared in `env` unfolded
fn type_def(def: &kir::TypeDef, env: &mut Env) -> Result<tir::TypeDef> {
    let ty = def.ty().type_check(env)?;
    env.declare_type(def.id(), env.unfold(&ty));
    let name = tir::Name::from(def.name().to_string()).with_span(def.span());
    Ok(tir::TypeDef::new(def.id(), name, ty).with_doc(def.doc().clone()))
}

/// the expression definition `def` declared in `env` with its type, from
/// the inference, even if its body fails: no error on its uses; then its
/// body checked
fn definition(def: &kir::ExprDef, env: &mut Env) -> Result<tir::ExprDef> {
    if let Some(Ok(ty)) = def.ty().map(|ty| ty.type_check(env)) {
        env.declare_expr(def.id(), env.unfold(&ty));
    }
    def.type_check(env).map_err(left_out)
}

/// the `tir` of `kir`: its definitions `types` and `exprs`, checked, in the
/// order of their ids; its commands as in `kir`
fn module(kir: &kir::Module, types: Vec<tir::TypeDef>, exprs: Vec<tir::ExprDef>) -> tir::Module {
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
    module
}

/// the command of `tir` for `cmd`; none for one left out (already
/// reported)
fn command(cmd: &kir::Command) -> Option<tir::Command> {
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
    type Output = Result<tir::Module>;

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
        Ok(module(self, types, exprs))
    }
}

/// its body checked, given its type
impl TypeChecking for &kir::ExprDef {
    type Output = Result<tir::ExprDef>;

    fn type_check(self, env: &Env) -> Result<tir::ExprDef> {
        let ty = self.ty().ok_or_else(reported)?.type_check(env)?;
        let body = check(self.body(), env.unfold(&ty), env)?;
        let def = tir::ExprDef::new(self.id(), self.name_node().clone(), body)
            .with_ty(ty, env)
            .map_err(|m| vec![error::unexpected_type(&m.expected, &m.found, m.span)])?
            .with_doc(self.doc().clone());
        Ok(def)
    }
}

/// `expr` checked for the type `expected`, unfolded: a number takes it if
/// it is an unsigned integer type the number fits (else `out_of_range`); a
/// number for any other type is typed as it is written, the mismatch is
/// found by the caller
fn check(expr: &kir::Expression, expected: tir::Type, env: &Env) -> Result<tir::Expression> {
    match (expr.kind(), expected) {
        (kir::ExpressionKind::Constant(kir::Constant::Number(n)), tir::Type::Builtin(expected)) => {
            number(n, expected)
        }
        _ => expr.type_check(env),
    }
}

/// the number `n` in the type `expected` if it is an unsigned integer type,
/// else in its own
fn number(n: &kir::Node<UInt>, expected: BuiltinType) -> Result<tir::Expression> {
    let ty = match expected {
        BuiltinType::Unsigned(ty) => ty,
        _ => n.value.ty(),
    };
    let value = (n.value.upcast(ty))
        .ok_or_else(|| vec![error::out_of_range(n.value.clone(), ty, n.span())])?;
    let span = n.span();
    Ok(tir::Expression::Constant(kir::Constant::Number(
        kir::Node { value, span },
    )))
}

/// the expression with its type: a variable has the type of its definition,
/// a number the smallest type that holds it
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
                let ty = ty.type_check(env)?;
                let ty = env.unfold(&ty);
                restrict(check(expr, ty, env)?, ty, env)
            }
            kir::ExpressionKind::Error(_) => Err(reported()),
        }
    }
}

/// the type as given, without error: a use of a type definition `env` has
/// (none for a broken one, already reported)
impl TypeChecking for &kir::Type {
    type Output = Result<tir::TypeAnnotation>;

    fn type_check(self, env: &Env) -> Result<tir::TypeAnnotation> {
        match self.kind() {
            kir::TypeKind::Builtin(builtin) => Ok(tir::TypeAnnotation::Builtin(builtin.clone())),
            kir::TypeKind::Variable(var) => match env.ty(var.value) {
                Some(_) => Ok(tir::TypeAnnotation::Variable(var.clone())),
                None => Err(reported()),
            },
            kir::TypeKind::Error(_) => Err(reported()),
        }
    }
}
