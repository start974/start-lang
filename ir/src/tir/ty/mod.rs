use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::{Names, Node, PrettyIn, TypeId};
use pp::pretty::*;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::common::BuiltinType;

// ============================================================================
// Type
// ============================================================================

/// a type unfolded, without span: a use of a type definition is replaced by
/// the type it stands for; the type of an expression (the span of a typed
/// node is the span of the node)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(BuiltinType),
}

impl Type {
    /// the builtin type
    pub fn builtin(&self) -> BuiltinType {
        match self {
            Type::Builtin(builtin) => *builtin,
        }
    }
}

/// the builtin type `builtin`, static: the type of a constant
impl From<BuiltinType> for &Type {
    fn from(builtin: BuiltinType) -> Self {
        match builtin {
            BuiltinType::Nat => &Type::Builtin(BuiltinType::Nat),
            BuiltinType::Bool => &Type::Builtin(BuiltinType::Bool),
            BuiltinType::Char => &Type::Builtin(BuiltinType::Char),
        }
    }
}

/// a node of `tir` that has a type
pub trait Typed {
    /// its type
    fn ty(&self) -> &Type;
}

impl Pretty for Type {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Type::Builtin(builtin) => theme.ty_var(&builtin.source_name()),
        }
    }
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

impl PrettyIn for TypeAnnotation {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        match self {
            TypeAnnotation::Builtin(builtin) => builtin.value.pretty(theme),
            TypeAnnotation::Variable(var) => theme.ty_var(&reference(names, var.value)),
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
