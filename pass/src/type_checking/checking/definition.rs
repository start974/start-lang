//! The type checking of the definitions: a type, an expression, and `main`.

use super::expression::reported;
use crate::type_checking::env::Env;
use crate::type_checking::error::{Error, LeftOut as _};
use crate::type_checking::{Result, TypeChecking, error};
use ir::builtin::{Integer, Unsigned};
use ir::kir::{self, Documented as _, Named as _};
use ir::location::{Spanned as _, SpannedSet as _};
use ir::tir::{self, TypeEnv as _, Typed as _};

// ============================================================================
// Type definition
// ============================================================================

/// the type definition `def`, declared in `env` unfolded
pub(super) fn type_def(def: &kir::TypeDef, env: &mut Env) -> Result<tir::TypeDef> {
    let ty = def.ty().type_check(env)?;
    env.declare_type(def.id(), env.unfold(&ty));
    let name = tir::Name::from(def.name().to_string()).with_span(def.span());
    Ok(tir::TypeDef::new(def.id(), name, ty).with_doc(def.doc().clone()))
}

// ============================================================================
// Expression definition
// ============================================================================

/// `errs`, the errors of a definition: its command is left out
pub(super) fn left_out(errs: Vec<Error>) -> Vec<Error> {
    errs.into_iter().map(Error::left_out).collect()
}

/// `main` checked: its type is `u8`, reported on its definition otherwise
pub(super) fn main(def: &tir::ExprDef) -> Result<()> {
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

/// the expression definition `def` declared in `env` with its type, from
/// the inference, even if its body fails: no error on its uses; then its
/// body checked
pub(super) fn definition(def: &kir::ExprDef, env: &mut Env) -> Result<tir::ExprDef> {
    if let Some(Ok(ty)) = def.ty().map(|ty| ty.type_check(env)) {
        env.declare_expr(def.id(), env.unfold(&ty));
    }
    def.type_check(env).map_err(left_out)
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
