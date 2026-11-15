//! The environment of the resolution: the modules resolved so far, and the
//! names of their last definitions.

use ir::kir::{self, NamedStore as _};
use std::collections::HashMap;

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
        for cmd in module.commands() {
            let (name, def) = match *cmd.kind() {
                kir::CommandKind::DefineExpr(id) => (module.name_of(id), kir::DefId::Expr(id)),
                kir::CommandKind::DefineType(id) => (module.name_of(id), kir::DefId::Type(id)),
                _ => continue,
            };
            self.names.insert(name.to_string(), def);
        }
        self.modules.push(module);
    }

    /// the definition `name` refers to
    pub(super) fn get(&self, name: &str) -> Option<kir::DefId> {
        self.names.get(name).copied()
    }
}
