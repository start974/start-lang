use crate::sir::{Documentation, Expression, Pattern, Type};

// ============================================================================
// Expression Definition
// ============================================================================

/// `pattern : ty := body`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionDefinition {
    pub doc: Option<Documentation>,
    pub pattern: Pattern,
    pub ty: Option<Type>,
    pub body: Expression,
}
