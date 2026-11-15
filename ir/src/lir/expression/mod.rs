use crate::lir::{Constant, ExprId};
use pp::pretty::*;

pub mod constant;

// ============================================================================
// Expression
// ============================================================================

/// expression of a global or of `main`: a constant, or the value of a global
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// constant value
    Constant(Constant),
    /// value of a global, defined before
    Global(ExprId),
}

impl Pretty for Expression {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Expression::Constant(c) => c.pretty(theme),
            Expression::Global(id) => theme.expr_var(&format!("#{id}")),
        }
    }
}
