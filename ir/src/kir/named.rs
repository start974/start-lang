//! What has a name: an item (`Named`), a store of items (`NamedStore`, `Names`), a use.

use super::{ExprId, TypeId};

// ============================================================================
// Named
// ============================================================================

/// an item with a name (a module, a definition)
pub trait Named {
    /// its name
    fn name(&self) -> &str;
}

// ============================================================================
// Named Store
// ============================================================================

/// a store whose items, of any kind of id, are named by their id
pub trait NamedStore<Id> {
    /// the name of the item `id`
    fn name_of(&self, id: Id) -> &str;
}

// ============================================================================
// Reference
// ============================================================================

/// the names of the definitions of either kind, to print the uses
pub trait Names: NamedStore<ExprId> + NamedStore<TypeId> {}

impl<T> Names for T where T: NamedStore<ExprId> + NamedStore<TypeId> + ?Sized {}

/// a use of the definition `id`: `name@id`
pub fn reference<N, Id>(names: &N, id: Id) -> String
where
    N: NamedStore<Id> + ?Sized,
    Id: Copy + std::fmt::Display,
{
    format!("{}@{id}", names.name_of(id))
}
