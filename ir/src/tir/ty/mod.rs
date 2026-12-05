//! The types of `tir`: a type unfolded, and what is needed to unfold and compare them.

use crate::printer::{AnnotateTypeBuiltin, DocBuilder};
use crate::tir::printer::Pretty;
use pretty::RcDoc;

mod annotation;
pub mod definition;
mod env;

pub use annotation::TypeAnnotation;
pub use env::{Mismatch, TypeEnv};

// ============================================================================
// Builtin
// ============================================================================

pub use crate::builtin::Type as BuiltinType;

// ============================================================================
// Type
// ============================================================================

/// a type unfolded, without span: a use of a type definition is replaced by
/// the type it stands for; the type of an expression (the span of a typed
/// node is the span of the node)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Builtin(BuiltinType),
}

/// a node of `tir` that has a type
pub trait Typed {
    /// its type
    fn ty(&self) -> Type;
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder, Aux> Pretty<Builder, Aux> for Type
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeBuiltin<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Type::Builtin(builtin) => RcDoc::text(builtin.source_name()).annotate_type_builtin(),
        }
    }
}
