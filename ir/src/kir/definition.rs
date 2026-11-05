use crate::kir::{Documentation, Node};
use crate::location::{Span, Spanned};
use std::fmt;

// ============================================================================
// Modules
// ============================================================================

/// identifier of a module, given by the resolution: its index in the arena
/// of the modules of the project
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleId(pub u32);

/// a module: a file, or an input of the TUI (no directories until the
/// projects, v0.3: every module is at the root)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleInfo {
    pub parent: Option<ModuleId>,
    pub name: String,
    /// the first `(** … *)` of the module, followed by a blank line
    pub doc: Option<Documentation>,
}

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================================
// Definition Identifiers
// ============================================================================

/// identifier of an expression definition, given by the resolution: its
/// module, and its index among the expression definitions of the module
/// (shown `module.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId {
    pub module: ModuleId,
    pub item: u32,
}

/// identifier of a type definition, given by the resolution: its module,
/// and its index among the type definitions of the module (shown
/// `module.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId {
    pub module: ModuleId,
    pub item: u32,
}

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
        write!(f, "{}.{}", self.module, self.item)
    }
}

impl fmt::Display for TypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.module, self.item)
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
// Definition Information
// ============================================================================

/// what is known about a definition before typing
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefInfo {
    /// defined name and its span
    pub name: Node<String>,
    /// span of the whole definition (`a : Nat := 3`, `T := Nat`)
    pub span: Span,
    pub doc: Option<Documentation>,
}

impl Spanned for DefInfo {
    fn span(&self) -> Span {
        self.span
    }
}
