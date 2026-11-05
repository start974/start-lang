pub use crate::kir::Identifier;
use crate::tir::{DefRef, Documentation, Type};

// ============================================================================
// Definition Information
// ============================================================================

/// what is known about a definition once typed
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefInfo {
    /// its kind is the kind of its id
    pub id: Identifier<DefRef>,
    /// type of an expression, or the type a type definition stands for
    pub ty: Type,
    pub doc: Option<Documentation>,
}
