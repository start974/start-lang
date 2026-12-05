//! The environment a type is unfolded in, and the mismatch of a body with its type.

use super::{Type, TypeAnnotation};
use crate::location::Span;
use crate::tir::TypeId;

// ============================================================================
// Type Environment
// ============================================================================

/// the types the type definitions stand for, unfolded; whether two types
/// agree
pub trait TypeEnv {
    /// the type the type definition `id` stands for
    fn ty(&self, id: TypeId) -> Option<&Type>;

    /// `annotation` unfolded; panics on a type definition it does not have
    /// (a bug of the caller: a broken definition is left out before)
    fn unfold(&self, annotation: &TypeAnnotation) -> Type {
        match annotation {
            TypeAnnotation::Builtin(builtin) => Type::Builtin(builtin.value),
            TypeAnnotation::Variable(var) => {
                (self.ty(var.value).cloned()).expect("a type definition of the env")
            }
        }
    }

    /// whether a value of the type `found` can be given the type `expected`
    fn compatible(&self, expected: &Type, found: &Type) -> bool {
        expected == found
    }
}

/// a body whose type is not compatible with the one given to it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// the type given, unfolded
    pub expected: Type,
    /// the type of the body
    pub found: Type,
    /// the span of the body, the thing to change
    pub span: Span,
}
