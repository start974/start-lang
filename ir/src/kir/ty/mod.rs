use crate::kir::{Node, Scope, TypeId};
use crate::location::{Span, Spanned};

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::builtin::Type as BuiltinType;

// ============================================================================
// Type
// ============================================================================

/// a type: built by `builtin`, `variable` or `error` only, so a use is always of a
/// definition of its scope
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type(TypeKind);

/// what a `Type` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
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
        Type(TypeKind::Builtin(builtin))
    }

    /// a use of the type definition `var`; panics if `scope` does not have
    /// it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<TypeId>) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(var.value), "a type of the scope");
        Type(TypeKind::Variable(var))
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Type(TypeKind::Error(span))
    }

    /// what it is
    pub fn kind(&self) -> &TypeKind {
        &self.0
    }
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self.kind() {
            TypeKind::Builtin(builtin) => builtin.span(),
            TypeKind::Variable(var) => var.span(),
            TypeKind::Error(span) => *span,
        }
    }
}
