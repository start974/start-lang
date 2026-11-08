//! The mode `Forward`: every name of a file visible in all of it (`.scod`).

use super::error;
use super::resolving::{declare_expr, declare_module, declare_type};
use super::scope::Scope;
use super::{Declare, Resolve, Result};
use ir::kir::ModuleStore as _;
use ir::location::{Span, Spanned as _};
use ir::{kir, sir};
use std::collections::HashMap;

// ============================================================================
// Forward
// ============================================================================

/// every definition of the file declared first, its name in scope over
/// those of the previous modules, then given back one by one in order to be
/// defined; a name is defined once in the file (`.scod`)
#[derive(Debug, Default, Clone)]
pub struct Forward {
    /// the expression definitions already given back: the next one is at
    /// this index in the module, declared in order by `declare_module`
    exprs: usize,
    /// as `exprs`, for the types
    types: usize,
    /// the span of the name of the first definition of each name of the file
    first: HashMap<String, Span>,
}

impl Declare for Forward {
    /// the module, then every definition of `file` declared in it, the
    /// first of each name in `scope`
    fn declare_module(
        &mut self,
        program: &mut kir::Program,
        scope: &mut Scope,
        file: &sir::File,
    ) -> kir::ModuleId {
        let id = declare_module(program, file);
        let module = program.building(id);
        for cmd in &file.commands {
            self.command(module, scope, cmd);
        }
        id
    }

    /// the id declared by `declare_module` for `def`, or an error if its name is
    /// defined before it in the file; the commands must be those of `declare_module`,
    /// in the same order
    fn declare_expr(
        &mut self,
        module: &mut kir::Module,
        def: &sir::ExpressionDefinition,
    ) -> Result<kir::ExprId> {
        let sir::Pattern::Variable(name) = &def.pattern;
        let id = module.exprs()[self.exprs].id();
        self.exprs += 1;
        self.once(name, id)
    }

    fn declare_type(
        &mut self,
        module: &mut kir::Module,
        def: &sir::TypeDefinition,
    ) -> Result<kir::TypeId> {
        let id = module.types()[self.types].id();
        self.types += 1;
        self.once(&def.name, id)
    }
}

impl Forward {
    /// declare the definition of `cmd` in `module`, after the others, and
    /// put its name in `scope` if it is the first of the file; nothing for a
    /// command that defines nothing
    fn command(&mut self, module: &mut kir::Module, scope: &mut Scope, cmd: &sir::Command) {
        match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                let sir::Pattern::Variable(name) = &def.pattern;
                let id = declare_expr(module, def);
                self.record(name);
                if self.is_first(name) {
                    scope.set_expr(&name.value, id);
                }
            }
            sir::CommandKind::TypeDefinition(def) => {
                let id = declare_type(module, def);
                self.record(&def.name);
                if self.is_first(&def.name) {
                    scope.set_type(&def.name.value, id);
                }
            }
            sir::CommandKind::Eval(_) | sir::CommandKind::TypeOf(_) | sir::CommandKind::Help(_) => {
            }
        }
    }

    /// `name` is defined in the file: kept if it is the first definition of
    /// its name
    fn record(&mut self, name: &sir::Node<String>) {
        self.first.entry(name.value.clone()).or_insert(name.span());
    }

    /// `name`, recorded, is the first definition of its name in the file
    fn is_first(&self, name: &sir::Node<String>) -> bool {
        self.first.get(&name.value) == Some(&name.span())
    }

    /// `id`, the definition `name`, or an error if it is not the first
    /// definition of its name
    fn once<I>(&self, name: &sir::Node<String>, id: I) -> Result<I> {
        if self.is_first(name) {
            Ok(id)
        } else {
            Err(error::defined_twice(&name.value, name.span()).into())
        }
    }
}

/// nothing: every name of the file is in scope since `Declare::declare_module`
impl Resolve for Forward {
    fn defined_expr(_: &mut Scope, _: &str, _: kir::ExprId) {}

    fn defined_type(_: &mut Scope, _: &str, _: kir::TypeId) {}
}
