use crate::kir::ExprId;

/// the expression definitions visible where an expression use is built: as
/// `TypeScope`, an id outside it panics
pub trait ExprScope {
    /// whether `id` is an expression definition of the scope
    fn has_expr(&self, id: ExprId) -> bool;
}
