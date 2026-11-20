use crate::location::{Span, Spanned};
use crate::tir::printer::{Ann, Pretty};
use crate::tir::{Node, TypeId};
use pretty::RcDoc;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::builtin::BuiltinType;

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

/// the builtin type `builtin`, static: the type of a constant
impl From<BuiltinType> for &Type {
    fn from(builtin: BuiltinType) -> Self {
        match builtin {
            BuiltinType::U8 => &Type::Builtin(BuiltinType::U8),
            BuiltinType::U16 => &Type::Builtin(BuiltinType::U16),
            BuiltinType::U32 => &Type::Builtin(BuiltinType::U32),
            BuiltinType::U64 => &Type::Builtin(BuiltinType::U64),
            BuiltinType::U128 => &Type::Builtin(BuiltinType::U128),
            BuiltinType::Usize => &Type::Builtin(BuiltinType::Usize),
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
    type Ann = Ann;

    fn pretty(&self) -> RcDoc<'_, Ann> {
        match self {
            Type::Builtin(builtin) => RcDoc::text(builtin.source_name()).annotate(Ann::TypeBuiltin),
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
