//! The patterns of `pir`: what a definition binds.

use crate::location::Spanned;
use crate::pir::DefinitionName;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Pattern
// ============================================================================

#[derive(Debug, Spanned)]
pub enum Pattern {
    Variable(Token<DefinitionName>),
}

impl From<Token<DefinitionName>> for Pattern {
    fn from(variable: Token<DefinitionName>) -> Self {
        Pattern::Variable(variable)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Pattern
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Pattern::Variable(var) => var.pretty(b),
        }
    }
}
