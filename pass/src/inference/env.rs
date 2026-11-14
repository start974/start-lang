//! The environment of the inference: the type of every expression
//! definition in scope; a sub env sees its parent and declares in itself,
//! so the inference of a module leaves the env it is given unchanged.

use ir::kir;
use std::collections::HashMap;

/// the types of the expression definitions in scope: those of the previous
/// modules, kept by the caller (`keep`), and those a sub env declares; a
/// clone is a snapshot
#[derive(Debug, Default, Clone)]
pub struct Env<'p> {
    parent: Option<&'p Env<'p>>,
    exprs: HashMap<kir::ExprId, kir::Type>,
}

impl Env<'_> {
    /// the types of `module`, inferred, for the next modules
    pub fn keep(&mut self, module: &kir::Module) {
        for def in module.exprs() {
            if let Some(ty) = def.ty() {
                self.declare(def.id(), ty.clone());
            }
        }
    }

    /// a sub env of `self`: it sees `self`, declares in itself
    pub(super) fn sub(&self) -> Env<'_> {
        Env {
            parent: Some(self),
            exprs: HashMap::new(),
        }
    }

    /// the type of the expression definition `id`, here or in a parent
    pub(super) fn expr(&self, id: kir::ExprId) -> Option<&kir::Type> {
        (self.exprs.get(&id)).or_else(|| self.parent?.expr(id))
    }

    /// declare the expression definition `id` of the type `ty`, here
    pub(super) fn declare(&mut self, id: kir::ExprId, ty: kir::Type) {
        self.exprs.insert(id, ty);
    }
}
