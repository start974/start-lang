//! The environment of the resolution: the modules resolved so far, and the
//! names of their last definitions.

use ir::kir::{self, Named as _, NamedStore as _};
use std::collections::HashMap;

// ============================================================================
// Env
// ============================================================================

/// the modules resolved so far, imported by the next file (the inputs of
/// the TUI), and the names in scope, kept by the caller (`keep`); one
/// namespace: a name is of an expression or of a type
// shortcut: no sub env, until a node opens a scope (a `let`)
#[derive(Debug, Default, Clone)]
pub struct Env {
    /// each module at the index of its id
    modules: Vec<kir::Module>,
    /// the last definition of each name
    names: HashMap<String, kir::DefId>,
}

impl Env {
    /// `module`, resolved, kept, its last definitions in scope, in the order
    /// of its commands: the next files import it
    pub fn keep(&mut self, module: kir::Module) {
        assert_eq!(module.id(), kir::ModuleId(self.count()), "the next module");
        for cmd in module.commands() {
            let (name, def) = match *cmd.kind() {
                kir::CommandKind::DefineExpr(id) => (module.name_of(id), kir::DefId::Expr(id)),
                kir::CommandKind::DefineType(id) => (module.name_of(id), kir::DefId::Type(id)),
                kir::CommandKind::Eval(_)
                | kir::CommandKind::TypeOf(_)
                | kir::CommandKind::HelpType(_)
                | kir::CommandKind::HelpExpr(_)
                | kir::CommandKind::LeftOut(_) => continue,
            };
            self.names.insert(name.to_string(), def);
        }
        self.modules.push(module);
    }

    /// the number of modules: the id of the next one
    pub fn count(&self) -> usize {
        self.modules.len()
    }

    /// the definition `name` refers to
    pub(super) fn get(&self, name: &str) -> Option<kir::DefId> {
        self.names.get(name).copied()
    }

    /// the module `id`
    fn module_of(&self, id: kir::ModuleId) -> Option<&kir::Module> {
        self.modules.get(id.0)
    }

    /// the expression definition `id`, of a module of this env, for a
    /// `Help` on it
    pub fn def_expr(&self, id: kir::ExprId) -> Option<&kir::ExprDef> {
        self.module_of(id.parent()).map(|module| &module[id])
    }

    /// as `def_expr`, for a type
    pub fn def_type(&self, id: kir::TypeId) -> Option<&kir::TypeDef> {
        self.module_of(id.parent()).map(|module| &module[id])
    }
}

// ============================================================================
// Scope
// ============================================================================

/// the names of the definitions of its modules, for a `Help` on one
impl kir::NamedStore<kir::ExprId> for Env {
    fn name_of(&self, id: kir::ExprId) -> &str {
        self.def_expr(id).expect("a definition of a module").name()
    }
}

impl kir::NamedStore<kir::TypeId> for Env {
    fn name_of(&self, id: kir::TypeId) -> &str {
        self.def_type(id).expect("a definition of a module").name()
    }
}

/// the expression definitions of every module
impl kir::Scope<kir::ExprId> for Env {
    fn has(&self, id: kir::ExprId) -> bool {
        self.module_of(id.parent()).is_some_and(|m| m.has(id))
    }
}

/// as for the expressions, the type definitions
impl kir::Scope<kir::TypeId> for Env {
    fn has(&self, id: kir::TypeId) -> bool {
        self.module_of(id.parent()).is_some_and(|m| m.has(id))
    }
}
