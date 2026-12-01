use crate::location::Spanned;
use crate::pir::Variable;
use crate::pir::printer::{Ann, Pretty, name};
use crate::printer::DocBuilder;
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Pattern
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Pattern::Variable(var) => name(var, Ann::DefinitionVariable),
        }
    }
}
