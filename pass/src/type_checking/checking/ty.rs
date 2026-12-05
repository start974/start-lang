//! The type checking of a type as given.

use super::expression::reported;
use crate::type_checking::env::Env;
use crate::type_checking::{Result, TypeChecking};
use ir::kir::{self};
use ir::tir::{self, TypeEnv as _};

// ============================================================================
// Type
// ============================================================================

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
