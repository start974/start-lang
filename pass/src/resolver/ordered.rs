//! The mode `Ordered`: the names of a file in source order (`.snbx`, the
//! TUI).

use super::resolving::{declare_expr, declare_module, declare_type};
use super::scope::Scope;
use super::{Declare, Resolve, Result};
use ir::{kir, sir};

// ============================================================================
// Ordered
// ============================================================================

/// in source order: each definition declared when it comes, its name in
/// scope after it (`.snbx`, the TUI)
#[derive(Debug, Default, Clone)]
pub struct Ordered;

impl Declare for Ordered {
    /// the module only: nothing declared before the definitions
    fn declare_module(
        &mut self,
        program: &mut kir::Program,
        _: &mut Scope,
        file: &sir::File,
    ) -> kir::ModuleId {
        declare_module(program, file)
    }

    /// `def` declared now; a name can be defined again
    fn declare_expr(
        &mut self,
        module: &mut kir::Module,
        def: &sir::ExpressionDefinition,
    ) -> Result<kir::ExprId> {
        Ok(declare_expr(module, def))
    }

    fn declare_type(
        &mut self,
        module: &mut kir::Module,
        def: &sir::TypeDefinition,
    ) -> Result<kir::TypeId> {
        Ok(declare_type(module, def))
    }
}

/// the name of a definition in scope after it: its body sees the previous
/// definition of its name
impl Resolve for Ordered {
    fn defined_expr(scope: &mut Scope, name: &str, id: kir::ExprId) {
        scope.set_expr(name, id);
    }

    fn defined_type(scope: &mut Scope, name: &str, id: kir::TypeId) {
        scope.set_type(name, id);
    }
}
