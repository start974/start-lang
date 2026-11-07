use crate::tir::{Documentation, ExprId, Type, TypeId};
use std::fmt;

// ============================================================================
// Identifier
// ============================================================================

/// a use of a definition: its name, and the id `I` of its definition
/// (`ExprId`, `TypeId`, or `DefId` for any; shown `a@0.3`)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier<I> {
    pub name: String,
    pub id: I,
}

impl<I> fmt::Display for Identifier<I>
where
    I: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name, self.id)
    }
}

// ============================================================================
// Definition Identifiers
// ============================================================================

/// any definition, for `DefInfo` and `Help`: types and expressions share one
/// namespace
#[deprecated(note = "use `ExprId` or `TypeId`: removed with `DefInfo` (step 4)")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefId {
    Type(TypeId),
    Expr(ExprId),
}

#[allow(deprecated)]
impl From<ExprId> for DefId {
    fn from(id: ExprId) -> Self {
        DefId::Expr(id)
    }
}

#[allow(deprecated)]
impl From<TypeId> for DefId {
    fn from(id: TypeId) -> Self {
        DefId::Type(id)
    }
}

#[allow(deprecated)]
impl fmt::Display for DefId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DefId::Type(id) => id.fmt(f),
            DefId::Expr(id) => id.fmt(f),
        }
    }
}

// ============================================================================
// Definition Information
// ============================================================================

/// what is known about a definition once typed
#[allow(deprecated)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefInfo {
    /// its kind is the kind of its id
    pub id: Identifier<DefId>,
    /// type of an expression, or the type a type definition stands for
    pub ty: Type,
    pub doc: Option<Documentation>,
}
