//! The patterns of `sir`: what a definition binds.

use crate::location::Spanned;
use crate::printer::{AnnotateDefinitionVariable, DocBuilder};
use crate::sir::Node;
use crate::sir::printer::Pretty;
use pretty::RcDoc;

// ============================================================================
// Pattern
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Pattern {
    /// the name defined
    Variable(Node<String>),
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Pattern
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Pattern::Variable(var) => {
                RcDoc::text(var.value.as_str()).annotate_definition_variable()
            }
        }
    }
}
