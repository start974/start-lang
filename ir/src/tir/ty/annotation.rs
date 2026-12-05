//! A type as given (written or inferred): what a `Help` shows, before it is unfolded.

use super::{BuiltinType, Type};
use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::tir::{Names, Node, TypeId};
use pretty::RcDoc;

// ============================================================================
// Type Annotation
// ============================================================================

/// a type as given (written or inferred), without error: what a `Help`
/// shows; a `TypeEnv` unfolds it
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeAnnotation {
    Builtin(Node<BuiltinType>),
    /// use of a type definition
    Variable(Node<TypeId>),
}

/// `ty` given at the span of the node
impl From<Node<Type>> for TypeAnnotation {
    fn from(ty: Node<Type>) -> Self {
        match ty.value {
            Type::Builtin(builtin) => TypeAnnotation::Builtin(Node {
                value: builtin,
                span: ty.span,
            }),
        }
    }
}

impl Spanned for TypeAnnotation {
    fn span(&self) -> Span {
        match self {
            TypeAnnotation::Builtin(builtin) => builtin.span(),
            TypeAnnotation::Variable(var) => var.span(),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<'n, Program, Builder> Pretty<Builder, &'n Program> for TypeAnnotation
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        let names = *b.aux();
        match self {
            TypeAnnotation::Builtin(builtin) => {
                RcDoc::text(builtin.value.source_name()).annotate(Annotation::TypeBuiltin)
            }
            TypeAnnotation::Variable(var) => {
                RcDoc::text(reference(names, var.value)).annotate(Annotation::TypeVariable)
            }
        }
    }
}
