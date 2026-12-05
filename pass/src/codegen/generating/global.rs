//! The global of a definition.

use super::expression::expression;
use ir::tir::Named as _;
use ir::{lir, tir};

// ============================================================================
// Global
// ============================================================================

/// the definition, a global
pub(super) fn global(def: &tir::ExprDef) -> lir::Global {
    lir::Global {
        id: def.id(),
        symbol: def.name().to_string(),
        init: expression(def.body()),
    }
}
