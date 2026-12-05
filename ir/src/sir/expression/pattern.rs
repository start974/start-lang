//! The patterns of `sir`: what a definition binds.

use crate::location::Spanned;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::Node;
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
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Pattern::Variable(var) => {
                RcDoc::text(var.value.as_str()).annotate(Annotation::DefinitionVariable)
            }
        }
    }
}
