use crate::location::Spanned;
use crate::pir::Variable;

// ============================================================================
// Pattern
// ============================================================================

#[derive(Debug, Spanned)]
pub enum Pattern {
    Variable(Variable),
}

impl From<Variable> for Pattern {
    fn from(variable: Variable) -> Self {
        Pattern::Variable(variable)
    }
}
