use crate::kir::{Documentation, Node};
use crate::location::{Span, Spanned};
use std::fmt;

// ============================================================================
// Definition Identifiers
// ============================================================================

/// identifier of an expression definition, given by the resolution and
/// unique in a project: the `n`-th expression definition gets `n`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId(pub usize);

/// identifier of a type definition, given by the resolution and unique in a
/// project: the `n`-th type definition gets `n`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId(pub usize);

/// any definition: types and expressions share one namespace
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefRef {
    Type(TypeId),
    Expr(ExprId),
}

impl From<ExprId> for DefRef {
    fn from(id: ExprId) -> Self {
        DefRef::Expr(id)
    }
}

impl From<TypeId> for DefRef {
    fn from(id: TypeId) -> Self {
        DefRef::Type(id)
    }
}

impl fmt::Display for ExprId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for TypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for DefRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DefRef::Type(id) => id.fmt(f),
            DefRef::Expr(id) => id.fmt(f),
        }
    }
}

// ============================================================================
// Identifier
// ============================================================================

/// a use of a definition: its name, and the id `I` given by the resolution
/// (`ExprId`, `TypeId`, or `DefRef` for any; shown `a@3`)
///
/// **Deprecated**: the name is already in the table of the definitions; a use
/// becomes its id alone (`Node<ExprId>`, …), printed from the environments
/// (v0.2.0-beta.3, step 3.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier<I> {
    pub name: String,
    pub id: I,
}

impl<I: fmt::Display> fmt::Display for Identifier<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name, self.id)
    }
}

// ============================================================================
// File Identifier
// ============================================================================

/// identifier of a file (a source) of a project: the `n`-th file resolved
/// gets `n`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId(pub u32);

// ============================================================================
// Definition Information
// ============================================================================

/// what is known about a definition before typing
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefInfo {
    /// defined name and its span
    pub name: Node<String>,
    pub file: FileId,
    /// span of the whole definition (`a : Nat := 3`, `T := Nat`)
    pub span: Span,
    pub doc: Option<Documentation>,
}

impl Spanned for DefInfo {
    fn span(&self) -> Span {
        self.span
    }
}
