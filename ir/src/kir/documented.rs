//! What has a documentation: an item (`Documented`) and a store of items (`DocumentedStore`).

use super::Documentation;
use crate::printer::{Annotation, DocBuilder, Pretty};
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

/// the documentation of a definition, if it has one
pub(crate) fn doc_of<'a, B, Aux>(b: &B, def: &'a impl Documented) -> Option<RcDoc<'a, Annotation>>
where
    B: DocBuilder<Aux>,
{
    let doc = def.doc();
    (!doc.is_empty()).then(|| doc.pretty(b))
}
