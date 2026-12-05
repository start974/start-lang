//! The patterns of `pir`: what a definition binds.

use crate::location::Spanned;
use crate::pir::DefinitionName;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateComment, AnnotateDefinitionVariable, AnnotateDocumentation, DocBuilder,
};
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Pattern::Variable(var) => var.pretty(b),
        }
    }
}
