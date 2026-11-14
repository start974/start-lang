//! The environment of the inference: the type of every expression
//! definition inferred so far, of the previous modules and of the one being
//! inferred.

use ir::kir;
use std::collections::HashMap;

/// the types of the expression definitions inferred so far; kept by the
/// caller between modules (the inputs of the TUI); a clone is a snapshot
#[derive(Debug, Default, Clone)]
pub struct Env {
    exprs: HashMap<kir::ExprId, kir::Type>,
}

impl Env {
    /// the type of the expression definition `id`, if inferred
    pub(super) fn expr(&self, id: kir::ExprId) -> Option<&kir::Type> {
        self.exprs.get(&id)
    }

    /// the expression definition `id` of the type `ty`
    pub(super) fn set_expr(&mut self, id: kir::ExprId, ty: kir::Type) {
        self.exprs.insert(id, ty);
    }
}
