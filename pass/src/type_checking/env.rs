//! The environment of the type checking: the type of every expression
//! definition and what every type definition stands for, unfolded; a sub
//! env sees its parent and declares in itself, so the type checking of a
//! module leaves the env it is given unchanged.

use ir::tir::{TypeEnv, Typed as _};
use ir::{kir, tir};
use std::collections::HashMap;

// ============================================================================
// Env
// ============================================================================

/// the types of the definitions in scope, unfolded: those of the previous
/// modules, kept by the caller, and those a sub env declares; a clone is a
/// snapshot
#[derive(Debug, Default, Clone)]
pub struct Env<'p> {
    parent: Option<&'p Env<'p>>,
    /// the type of each expression definition
    exprs: HashMap<kir::ExprId, tir::Type>,
    /// the type each type definition stands for
    types: HashMap<kir::TypeId, tir::Type>,
}

impl Env<'_> {
    /// the types of `module`, checked, for the next modules
    pub fn keep(&mut self, module: &tir::Module) {
        for def in module.types() {
            let ty = self.unfold_in(module, def.ty());
            self.declare_type(def.id(), ty);
        }
        for def in module.exprs() {
            self.declare_expr(def.id(), def.ty());
        }
    }

    /// `ty` unfolded, a use of a type definition of `module` not kept yet
    /// unfolded in `module` (a forward use)
    fn unfold_in(&self, module: &tir::Module, ty: &tir::TypeAnnotation) -> tir::Type {
        match ty {
            tir::TypeAnnotation::Variable(var) if self.ty(var.value).is_none() => {
                self.unfold_in(module, module[var.value].ty())
            }
            tir::TypeAnnotation::Builtin(_) | tir::TypeAnnotation::Variable(_) => self.unfold(ty),
        }
    }

    /// `f` in a sub env of `self`: it sees `self`, declares in itself; what
    /// it declares is gone after it
    pub fn sub<T>(&self, f: impl FnOnce(&mut Env) -> T) -> T {
        f(&mut Env {
            parent: Some(self),
            exprs: HashMap::new(),
            types: HashMap::new(),
        })
    }

    /// the type of the expression definition `id`, here or in a parent
    pub fn expr(&self, id: kir::ExprId) -> Option<&tir::Type> {
        (self.exprs.get(&id)).or_else(|| self.parent?.expr(id))
    }

    /// declare the expression definition `id` of the type `ty`, here
    pub fn declare_expr(&mut self, id: kir::ExprId, ty: tir::Type) {
        self.exprs.insert(id, ty);
    }

    /// declare the type definition `id` standing for `ty`, here
    pub fn declare_type(&mut self, id: kir::TypeId, ty: tir::Type) {
        self.types.insert(id, ty);
    }
}

// ============================================================================
// Type environment
// ============================================================================

impl TypeEnv for Env<'_> {
    fn ty(&self, id: kir::TypeId) -> Option<&tir::Type> {
        (self.types.get(&id)).or_else(|| self.parent?.ty(id))
    }
}
