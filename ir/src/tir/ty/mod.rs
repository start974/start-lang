use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::printer::{AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder};
use crate::tir::printer::Pretty;
use crate::tir::{Names, Node, TypeId};
use pretty::RcDoc;

pub mod definition;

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

impl<'n, Program, Builder> Pretty<Builder, &'n Program> for TypeAnnotation
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateTypeBuiltin<'x, Builder::Annot> + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self {
            TypeAnnotation::Builtin(builtin) => {
                RcDoc::text(builtin.value.source_name()).annotate_type_builtin()
            }
            TypeAnnotation::Variable(var) => {
                RcDoc::text(reference(names, var.value)).annotate_type_variable()
            }
        }
    }
}
