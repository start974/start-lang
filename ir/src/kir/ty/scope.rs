use crate::kir::TypeId;

/// the type definitions visible where a type use is built: a use is only made
/// of an id of its scope. An id outside it is a bug of the caller (ids are
/// made by `kir` only), so the constructors of the uses panic on it
pub trait TypeScope {
    /// whether `id` is a type definition of the scope
    fn has_type(&self, id: TypeId) -> bool;
}
