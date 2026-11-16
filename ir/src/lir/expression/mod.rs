use crate::lir::{Constant, ExprId};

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
