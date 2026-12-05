//! The expression of a global or of an output.

use ir::{lir, tir};

// ============================================================================
// Expression
// ============================================================================

/// the expression: a use is of the global named by its id
pub(super) fn expression(expr: &tir::Expression) -> lir::Expression {
    match expr {
        tir::Expression::Literal(c) => lir::Expression::Literal(c.value.clone()),
        tir::Expression::Variable(var, _) => lir::Expression::Global(var.value),
    }
}
