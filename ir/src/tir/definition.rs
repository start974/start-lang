use crate::tir::{DefId, Documentation, Type};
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
// Definition Information
// ============================================================================

/// what is known about a definition once typed
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefInfo {
    /// its kind is the kind of its id
    pub id: Identifier<DefId>,
    /// type of an expression, or the type a type definition stands for
    pub ty: Type,
    pub doc: Option<Documentation>,
}
