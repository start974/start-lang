//! What has a documentation: an item (`Documented`) and a store of items (`DocumentedStore`).

use super::Documentation;

// ============================================================================
// Documented
// ============================================================================

/// an item with a documentation (a module, a definition), empty by default
pub trait Documented {
    /// its documentation, empty when there is none
    fn doc(&self) -> &Documentation;

    /// documented by `doc`, replacing its documentation
    fn set_doc(&mut self, doc: Documentation);

    /// documented by `doc`, replacing its documentation
    fn with_doc(mut self, doc: Documentation) -> Self
    where
        Self: Sized,
    {
        self.set_doc(doc);
        self
    }
}

// ============================================================================
// Documented Store
// ============================================================================

/// a store whose items, of any kind of id (`ModuleId`, `ExprId`, `TypeId`), are
/// documented by their id
pub trait DocumentedStore<Id> {
    /// the item `id` documented by `doc`, replacing its documentation
    fn set_doc_of(&mut self, id: Id, doc: Documentation);
}
