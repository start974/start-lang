use crate::lir::{ExprId, Expression, Global};

// ============================================================================
// Module
// ============================================================================

/// the code of a module: its globals in topological order, each one after
/// the globals it uses (of this module or of a previous one); then `main`,
/// the values to get back at the end, in the order of the commands
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub globals: Vec<Global>,
    pub main: Vec<Output>,
}

/// a value to get back at the end: `expr`, the expression of the `Eval`
/// `id` of `tir`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub id: ExprId,
    pub expr: Expression,
}
