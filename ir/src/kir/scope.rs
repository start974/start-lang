//! The definitions of a module: of either kind (`DefId`), and the scope of a use (`Scope`).

use super::{ExprId, TypeId};

// ============================================================================
// Definition Identifier
// ============================================================================

/// a definition of either kind: a vertex of the dependency graph of its
/// module (`Module::deps`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefId {
    Expr(ExprId),
    Type(TypeId),
}

// ============================================================================
// Scope
// ============================================================================

/// the definitions visible where a use is built, of any kind of id
/// (`ExprId`, `TypeId`): a use is only made of an id of its scope. An
/// id outside it is a bug of the caller (ids are made by `kir` only), so the
/// constructors of the uses panic on it
pub trait Scope<Id> {
    /// whether `id` is a definition of the scope
    fn has(&self, id: Id) -> bool;
}
