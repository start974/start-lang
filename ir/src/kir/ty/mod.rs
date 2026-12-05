//! The types of `kir`: a builtin type or a use of a type definition.

use crate::kir::printer::Pretty;
use crate::kir::{Names, Node, Scope, TypeId, reference};
use crate::location::{Span, Spanned};
use crate::printer::{AnnotateError, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder};
use pretty::RcDoc;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::builtin::Type as BuiltinType;

// ============================================================================
// Type
// ============================================================================

/// a type: a built-in one, a use of a type definition of its scope, or what
/// could not be built; its constructors (`builtin`, `variable`, `error`) check
/// that a use is of a definition of its scope
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(Node<BuiltinType>),
    /// use of a type definition, resolved by the resolution
    Variable(Node<TypeId>),
    /// what the resolution could not build, at its span: its error is
    /// reported, the passes after it do not report it again
    Error(Span),
}

impl Type {
    /// the built-in type `builtin`
    pub fn builtin(builtin: Node<BuiltinType>) -> Self {
        Type::Builtin(builtin)
    }

    /// a use of the type definition `var`; panics if `scope` does not have
    /// it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<TypeId>) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(var.value), "a type of the scope");
        Type::Variable(var)
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Type::Error(span)
    }
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Type::Builtin(builtin) => builtin.span(),
            Type::Variable(var) => var.span(),
            Type::Error(span) => *span,
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Type
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateError<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self {
            Type::Builtin(builtin) => {
                RcDoc::text(builtin.value.source_name()).annotate_type_builtin()
            }
            Type::Variable(var) => {
                RcDoc::text(reference(names, var.value)).annotate_type_variable()
            }
            Type::Error(_) => RcDoc::text("<error>").annotate_error(),
        }
    }
}
