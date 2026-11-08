//! The names in scope: one namespace for the expressions and the types.

use super::Result;
use super::error::{self, Expected};
use ir::kir;
use ir::kir::NamedStore as _;
use ir::location::Spanned as _;
use ir::sir;
use std::collections::HashMap;

/// the definition each name refers to at this point, of either kind: a name
/// is in `exprs` or in `types`, never in both
#[derive(Debug, Default, Clone)]
pub struct Scope {
    /// the expression definition each name refers to now
    exprs: HashMap<String, kir::ExprId>,
    /// as `exprs`, for the types
    types: HashMap<String, kir::TypeId>,
}

impl Scope {
    /// the names in scope after the defined modules of `program`: each name
    /// refers to its last definition, in the order of the modules and of
    /// their commands
    pub(super) fn of(program: &kir::Program) -> Self {
        let mut scope = Self::default();
        let modules = program.modules().iter().filter(|m| m.is_defined());
        for cmd in modules.flat_map(kir::Module::commands) {
            match *cmd.kind() {
                kir::CommandKind::DefineExpr(id) => scope.set_expr(program.name_of(id), id),
                kir::CommandKind::DefineType(id) => scope.set_type(program.name_of(id), id),
                _ => {}
            }
        }
        scope
    }

    /// `name` refers to the expression definition `id`, of whatever kind it
    /// was before
    pub(super) fn set_expr(&mut self, name: &str, id: kir::ExprId) {
        self.types.remove(name);
        self.exprs.insert(name.to_string(), id);
    }

    /// as `set_expr`, for a type
    pub(super) fn set_type(&mut self, name: &str, id: kir::TypeId) {
        self.exprs.remove(name);
        self.types.insert(name.to_string(), id);
    }

    /// the expression definition `var` refers to
    pub(super) fn expr(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::ExprId>> {
        let name = &var.value;
        let span = var.span();
        match self.exprs.get(name) {
            Some(&value) => Ok(kir::Node { value, span }),
            None if self.types.contains_key(name) => {
                Err(error::type_used_as_expression(name, span).into())
            }
            None => Err(error::variable_not_found(name, Expected::Expression, span).into()),
        }
    }

    /// the type definition `var` refers to
    pub(super) fn ty(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::TypeId>> {
        let (name, span) = (&var.value, var.span());
        match self.types.get(name) {
            Some(&value) => Ok(kir::Node { value, span }),
            None if self.exprs.contains_key(name) => {
                Err(error::expression_used_as_type(name, span).into())
            }
            None => Err(error::variable_not_found(name, Expected::Type, span).into()),
        }
    }
}
