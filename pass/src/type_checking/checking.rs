//! `TypeChecking` on the nodes of the kir: a module checks its definitions
//! in the order of the dependency graph; a definition is given its type if
//! its body is compatible; an expression gets its type; a type is kept as
//! given, without error, unfolded by the env.

use super::env::Env;
use super::error::{Error, LeftOut as _};
use super::{Result, TypeChecking, error};
use diagnostic::{ResultErrors as _, all};
use ir::builtin::{Integer, Unsigned};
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

/// `main` checked: its type is `u8`, reported on its definition otherwise
fn main(def: &tir::ExprDef) -> Result<()> {
    let u8 = tir::Type::Builtin(tir::ty::BuiltinType::Integer(Integer::Unsigned(
        Unsigned::U8,
    )));
    match def.ty() == u8 {
        true => Ok(()),
        false => Err(left_out(vec![error::unexpected_type(
            &u8,
            &def.ty(),
            def.span(),
        )])),
    }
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
fn module(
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

/// its body checked, given its type
impl TypeChecking for &kir::ExprDef {
    type Output = tir::ExprDef;

    fn type_check(self, env: &Env) -> Result<tir::ExprDef> {
        let ty = self.ty().ok_or_else(reported)?.type_check(env)?;
        let body = self.body().type_check(env)?;
        let def = tir::ExprDef::new(self.id(), self.name_node().clone(), body)
            .with_ty(ty, env)
            .map_err(|m| vec![error::unexpected_type(&m.expected, &m.found, m.span)])?
            .with_doc(self.doc().clone());
        Ok(def)
    }
}

/// the constant with its type: a number has its own (the suffix, or the type
/// the inference gave); one without is a bug of the caller: the inference comes
/// before the type checking, and its errors stop it
impl TypeChecking for &kir::Node<kir::Constant> {
    type Output = tir::Node<tir::Constant>;

    fn type_check(self, _env: &Env) -> Result<tir::Node<tir::Constant>> {
        use kir::Constant as K;
        use tir::Constant as T;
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

/// the expression with its type: a variable has the type of its definition,
/// a number the smallest type that holds it
impl TypeChecking for &kir::Expression {
    type Output = tir::Expression;

    fn type_check(self, env: &Env) -> Result<tir::Expression> {
        match self {
            kir::Expression::Constant(c) => c.type_check(env).map(tir::Expression::Constant),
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

/// the type as given, without error: a use of a type definition `env` has
/// (none for a broken one, already reported)
impl TypeChecking for &kir::Type {
    type Output = tir::TypeAnnotation;

    fn type_check(self, env: &Env) -> Result<tir::TypeAnnotation> {
        match self {
            kir::Type::Builtin(builtin) => Ok(tir::TypeAnnotation::Builtin(builtin.clone())),
            kir::Type::Variable(var) => match env.ty(var.value) {
                Some(_) => Ok(tir::TypeAnnotation::Variable(var.clone())),
                None => Err(reported()),
            },
            kir::Type::Error(_) => Err(reported()),
        }
    }
}
