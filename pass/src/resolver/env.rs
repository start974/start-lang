//! The environment of the resolution: the modules, the one being built, and
//! the names in scope, in a linked list of levels (`Scope::sub`); the mode
//! (`ResolveForward`, `ResolveShadowed`) is picked by each node, not by it.

use super::Result;
use super::error::{self, Expected};
use ir::kir::{self, NamedStore as _};
use ir::location::Spanned as _;
use ir::sir;
use std::collections::HashMap;
use std::rc::Rc;

// ============================================================================
// Table
// ============================================================================

/// the names defined at one level: one namespace, a name is in `exprs` or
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
// Scope
// ============================================================================

/// the modules resolved so far, imported by the next file (the inputs of
/// the TUI), and the names in scope: a linked list of levels, the innermost
/// first, each one over its parent (`Scope::sub`); a clone is a snapshot,
/// cheap: a level is copied only when written while shared
#[derive(Debug, Default, Clone)]
pub struct Scope {
    /// this level
    level: Rc<Level>,
    /// the enclosing levels, read only
    parent: Option<Rc<Scope>>,
}

/// what one level of a `Scope` defines
#[derive(Debug, Default, Clone)]
struct Level {
    /// the modules of this level, each one at the index of its id
    modules: Vec<kir::Module>,
    /// the names defined at this level
    table: Table,
}

impl Scope {
    /// `f` in a new level over `self`, which it reads only: what it defines
    /// is gone after it
    pub fn sub<T>(&self, f: impl FnOnce(&mut Self) -> T) -> T {
        f(&mut Self {
            level: Rc::default(),
            parent: Some(Rc::new(self.clone())),
        })
    }

    /// the modules of this level
    pub(super) fn modules(&mut self) -> &mut Vec<kir::Module> {
        &mut Rc::make_mut(&mut self.level).modules
    }

    /// `module`, resolved, kept at this level, its last definitions in
    /// scope: the next files import it
    pub fn keep(&mut self, module: kir::Module) {
        self.import(&module);
        self.modules().push(module);
    }

    /// the number of modules, of every level: the id of the next one
    pub(super) fn count(&self) -> usize {
        self.level.modules.len() + self.parent.as_ref().map_or(0, |p| p.count())
    }

    /// the module being built: the last one of this level
    pub(super) fn module(&mut self) -> &mut kir::Module {
        self.modules().last_mut().expect("a module being built")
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

    /// `name` refers to the expression definition `id` in the innermost
    /// table, of whatever kind it was before
    pub(super) fn set_expr(&mut self, name: &str, id: kir::ExprId) {
        let table = self.innermost();
        table.types.remove(name);
        table.exprs.insert(name.to_string(), id);
    }

    /// as `set_expr`, for a type
    pub(super) fn set_type(&mut self, name: &str, id: kir::TypeId) {
        let table = self.innermost();
        table.exprs.remove(name);
        table.types.insert(name.to_string(), id);
    }

    /// an error if `name` is already defined at this level
    pub(super) fn once(&self, name: &sir::Node<String>) -> Result<()> {
        match &self.level.table {
            table if table.has(&name.value) => {
                Err(error::defined_twice(&name.value, name.span()).into())
            }
            _ => Ok(()),
        }
    }

    /// the expression definition `var` refers to, in the innermost table
    /// that has its name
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

    /// the table of the innermost level that has `name`
    fn lookup(&self, name: &str) -> Option<&Table> {
        match &self.level.table {
            table if table.has(name) => Some(table),
            _ => self.parent.as_ref()?.lookup(name),
        }
    }

    /// the table of this level
    fn innermost(&mut self) -> &mut Table {
        &mut Rc::make_mut(&mut self.level).table
    }
}

/// the expression definitions of every module
impl kir::Scope<kir::ExprId> for Scope {
    fn has(&self, id: kir::ExprId) -> bool {
        self.level.modules.iter().any(|m| m.has(id))
            || self.parent.as_ref().is_some_and(|p| p.has(id))
    }
}

/// as for the expressions, the type definitions
impl kir::Scope<kir::TypeId> for Scope {
    fn has(&self, id: kir::TypeId) -> bool {
        self.level.modules.iter().any(|m| m.has(id))
            || self.parent.as_ref().is_some_and(|p| p.has(id))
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
        let mut env = Scope::default();
        let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
        let a = module.declare_expr(name("a"), Span::new(0, 1));
        let t = module.declare_type(name("a"), Span::new(0, 1));
        env.modules().push(module);
        env.set_expr("a", a);
        env.sub(|env| {
            env.set_type("a", t);
            assert_eq!(env.ty(&name("a")).map(|n| n.value).ok(), Some(t));
            // the outer `a` is hidden
            assert!(env.expr(&name("a")).is_err());
            // defined at this level only
            assert!(env.once(&name("a")).is_err());
            assert!(env.once(&name("b")).is_ok());
            // the modules of the parent
            assert_eq!(env.count(), 1);
            assert!(kir::Scope::has(&*env, a));
            // a sub-environment of a sub-environment: a linked list
            env.sub(|env| assert_eq!(env.ty(&name("a")).map(|n| n.value).ok(), Some(t)));
        });
        assert_eq!(env.expr(&name("a")).map(|n| n.value).ok(), Some(a));
        assert!(env.ty(&name("b")).is_err());
    }
}
