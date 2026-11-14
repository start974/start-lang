//! The environment of the resolution: the modules, the one being built, and
//! the names in scope, in a linked list of envs (`Env::sub`); the mode
//! (`ResolveForward`, `ResolveShadowed`) is picked by each node, not by it.

use super::Result;
use super::error::{self, Expected};
use ir::kir::{self, Named as _, NamedStore as _};
use ir::location::Spanned as _;
use ir::sir;
use std::collections::HashMap;

// ============================================================================
// Table
// ============================================================================

/// the names defined in one env: one namespace, a name is in `exprs` or
/// in `types`, never in both
#[derive(Debug, Default, Clone)]
struct Table {
    /// the expression definition each name refers to
    exprs: HashMap<String, kir::ExprId>,
    /// as `exprs`, for the types
    types: HashMap<String, kir::TypeId>,
}

impl Table {
    fn has(&self, name: &str) -> bool {
        self.exprs.contains_key(name) || self.types.contains_key(name)
    }
}

// ============================================================================
// Env
// ============================================================================

/// the modules resolved so far, imported by the next file (the inputs of
/// the TUI), and the names in scope, kept by the caller (`keep`); a sub env
/// sees its parent and defines in itself (`Env::sub`), its parent is
/// unchanged; a clone is a snapshot
#[derive(Debug, Default, Clone)]
pub struct Env<'p> {
    /// the enclosing env, read only
    parent: Option<&'p Env<'p>>,
    /// the modules of this env, each one at the index of its id
    modules: Vec<kir::Module>,
    /// the names defined in this env
    table: Table,
}

impl Env<'_> {
    /// a sub env of `self`: it sees `self`, defines in itself
    pub(super) fn sub(&self) -> Env<'_> {
        Env {
            parent: Some(self),
            modules: Vec::new(),
            table: Table::default(),
        }
    }

    /// the modules of this env
    pub(super) fn modules(&mut self) -> &mut Vec<kir::Module> {
        &mut self.modules
    }

    /// `module`, resolved, kept in this env, its last definitions in scope:
    /// the next files import it
    pub fn keep(&mut self, module: kir::Module) {
        self.import(&module);
        self.modules.push(module);
    }

    /// the number of modules, of this env and its parents: the id of the
    /// next one
    pub(super) fn count(&self) -> usize {
        self.modules.len() + self.parent.map_or(0, |p| p.count())
    }

    /// the module `id`, here or in a parent
    fn module_of(&self, id: kir::ModuleId) -> Option<&kir::Module> {
        (self.modules.iter().find(|module| module.id() == id))
            .or_else(|| self.parent?.module_of(id))
    }

    /// the expression definition `id`, of a module of this env or of a
    /// parent, for a `Help` on it
    pub fn def_expr(&self, id: kir::ExprId) -> Option<&kir::ExprDef> {
        self.module_of(id.parent()).map(|module| &module[id])
    }

    /// as `def_expr`, for a type
    pub fn def_type(&self, id: kir::TypeId) -> Option<&kir::TypeDef> {
        self.module_of(id.parent()).map(|module| &module[id])
    }

    /// the module being built: the last one of this env
    pub(super) fn module(&mut self) -> &mut kir::Module {
        self.modules.last_mut().expect("a module being built")
    }

    /// the last definitions of `module` in scope, in the order of its
    /// commands
    pub(super) fn import(&mut self, module: &kir::Module) {
        for cmd in module.commands() {
            match *cmd.kind() {
                kir::CommandKind::DefineExpr(id) => self.set_expr(module.name_of(id), id),
                kir::CommandKind::DefineType(id) => self.set_type(module.name_of(id), id),
                _ => {}
            }
        }
    }

    /// `name` refers to the expression definition `id` in this env, of
    /// whatever kind it was before
    pub(super) fn set_expr(&mut self, name: &str, id: kir::ExprId) {
        self.table.types.remove(name);
        self.table.exprs.insert(name.to_string(), id);
    }

    /// as `set_expr`, for a type
    pub(super) fn set_type(&mut self, name: &str, id: kir::TypeId) {
        self.table.exprs.remove(name);
        self.table.types.insert(name.to_string(), id);
    }

    /// an error if `name` is already defined in this env
    pub(super) fn once(&self, name: &sir::Node<String>) -> Result<()> {
        match &self.table {
            table if table.has(&name.value) => {
                Err(error::defined_twice(&name.value, name.span()).into())
            }
            _ => Ok(()),
        }
    }

    /// the expression definition `var` refers to, in the innermost env that
    /// has its name
    pub(super) fn expr(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::ExprId>> {
        let (name, span) = (&var.value, var.span());
        match self.lookup(name).map(|table| table.exprs.get(name)) {
            Some(Some(&value)) => Ok(kir::Node { value, span }),
            Some(None) => Err(error::type_used_as_expression(name, span).into()),
            None => Err(error::variable_not_found(name, Expected::Expression, span).into()),
        }
    }

    /// as `expr`, for a type
    pub(super) fn ty(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::TypeId>> {
        let (name, span) = (&var.value, var.span());
        match self.lookup(name).map(|table| table.types.get(name)) {
            Some(Some(&value)) => Ok(kir::Node { value, span }),
            Some(None) => Err(error::expression_used_as_type(name, span).into()),
            None => Err(error::variable_not_found(name, Expected::Type, span).into()),
        }
    }

    /// the table of the innermost env that has `name`
    fn lookup(&self, name: &str) -> Option<&Table> {
        match &self.table {
            table if table.has(name) => Some(table),
            _ => self.parent?.lookup(name),
        }
    }
}

/// the names of the definitions of its modules, for a `Help` on one
impl kir::NamedStore<kir::ExprId> for Env<'_> {
    fn name_of(&self, id: kir::ExprId) -> &str {
        self.def_expr(id).expect("a definition of a module").name()
    }
}

impl kir::NamedStore<kir::TypeId> for Env<'_> {
    fn name_of(&self, id: kir::TypeId) -> &str {
        self.def_type(id).expect("a definition of a module").name()
    }
}

/// the expression definitions of every module
impl kir::Scope<kir::ExprId> for Env<'_> {
    fn has(&self, id: kir::ExprId) -> bool {
        self.modules.iter().any(|m| m.has(id)) || self.parent.is_some_and(|p| p.has(id))
    }
}

/// as for the expressions, the type definitions
impl kir::Scope<kir::TypeId> for Env<'_> {
    fn has(&self, id: kir::TypeId) -> bool {
        self.modules.iter().any(|m| m.has(id)) || self.parent.is_some_and(|p| p.has(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ir::kir::{ExprStore as _, TypeStore as _};
    use ir::location::{SourceId, Span};

    fn name(value: &str) -> sir::Node<String> {
        sir::Node {
            value: value.to_string(),
            span: Span::new(0, 1),
        }
    }

    #[test]
    fn a_sub_environment_shadows_then_is_gone() {
        let mut env = Env::default();
        let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
        let a = module.declare_expr(name("a"), Span::new(0, 1));
        let t = module.declare_type(name("a"), Span::new(0, 1));
        env.modules().push(module);
        env.set_expr("a", a);
        {
            let mut sub = env.sub();
            sub.set_type("a", t);
            assert_eq!(sub.ty(&name("a")).map(|n| n.value).ok(), Some(t));
            // the outer `a` is hidden
            assert!(sub.expr(&name("a")).is_err());
            // defined in this env only
            assert!(sub.once(&name("a")).is_err());
            assert!(sub.once(&name("b")).is_ok());
            // the modules of the parent
            assert_eq!(sub.count(), 1);
            assert!(kir::Scope::has(&sub, a));
            // a sub env of a sub env: a linked list
            let sub2 = sub.sub();
            assert_eq!(sub2.ty(&name("a")).map(|n| n.value).ok(), Some(t));
        }
        assert_eq!(env.expr(&name("a")).map(|n| n.value).ok(), Some(a));
        assert!(env.ty(&name("b")).is_err());
    }
}
