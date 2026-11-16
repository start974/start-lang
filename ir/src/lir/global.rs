use crate::lir::{ExprId, Expression};

// ============================================================================
// Global
// ============================================================================

/// global value: `global #id symbol := init`, its value computed once
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    /// the id of its definition in `tir`
    pub id: ExprId,
    /// name for debugging (`a`), never used to find the global
    pub symbol: String,
    pub init: Expression,
}
