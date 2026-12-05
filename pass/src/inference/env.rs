//! The environment of the inference: the type of every expression
//! definition in scope; a sub env sees its parent and declares in itself,
//! so the inference of a module leaves the env it is given unchanged.

use ir::builtin::Type as BuiltinType;
use ir::kir;
use std::collections::HashMap;

// ============================================================================
// Env
// ============================================================================

/// the types of the expression definitions in scope: those of the previous
/// modules, kept by the caller (`keep`), and those a sub env declares; a
/// clone is a snapshot
#[derive(Debug, Default, Clone)]
pub struct Env<'p> {
    parent: Option<&'p Env<'p>>,
    exprs: HashMap<kir::ExprId, kir::Type>,
    /// what each type definition stands for
    types: HashMap<kir::TypeId, BuiltinType>,
}

impl Env<'_> {
    /// the types of `module`, inferred, for the next modules
    pub fn keep(&mut self, module: &kir::Module) {
        for def in module.types() {
            self.declare_type(def.id(), def.ty());
        }
        for def in module.exprs() {
            if let Some(ty) = def.ty() {
                self.declare(def.id(), ty.clone());
            }
        }
    }

    /// a sub env of `self`: it sees `self`, declares in itself
    pub fn sub(&self) -> Env<'_> {
        Env {
            parent: Some(self),
            exprs: HashMap::new(),
            types: HashMap::new(),
        }
    }

    /// the type of the expression definition `id`, here or in a parent
    pub fn expr(&self, id: kir::ExprId) -> Option<&kir::Type> {
        (self.exprs.get(&id)).or_else(|| self.parent?.expr(id))
    }

    /// declare the expression definition `id` of the type `ty`, here
    pub fn declare(&mut self, id: kir::ExprId, ty: kir::Type) {
        self.exprs.insert(id, ty);
    }

    /// declare the type definition `id` standing for `ty`, here, unfolded: a
    /// use of a type definition already declared is replaced by what it stands
    /// for; nothing for an error or a use not declared (a cycle, reported by
    /// the resolution)
    pub fn declare_type(&mut self, id: kir::TypeId, ty: &kir::Type) {
        let unfolded = match ty {
            kir::Type::Builtin(builtin) => Some(builtin.value),
            kir::Type::Variable(var) => self.ty(var.value),
            kir::Type::Error(_) => None,
        };
        if let Some(unfolded) = unfolded {
            self.types.insert(id, unfolded);
        }
    }

    /// what the type definition `id` stands for, unfolded, here or in a parent
    pub fn ty(&self, id: kir::TypeId) -> Option<BuiltinType> {
        (self.types.get(&id).copied()).or_else(|| self.parent?.ty(id))
    }
}
