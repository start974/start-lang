//! `kir`: each part on its public API

mod command;
mod constant;
mod dependencies;
mod expr_def;
mod expression;
mod module;
mod ty;
mod type_def;

use ir::kir::{ExprId, Scope, TypeId};

/// a scope of every definition, for the tests that build their uses by hand
struct AnyScope;

impl Scope<TypeId> for AnyScope {
    fn has(&self, _: TypeId) -> bool {
        true
    }
}

impl Scope<ExprId> for AnyScope {
    fn has(&self, _: ExprId) -> bool {
        true
    }
}
