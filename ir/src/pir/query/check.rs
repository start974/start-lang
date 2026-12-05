//! The `#check` query: its keyword and its expression.

use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Query;
use pretty::RcDoc;

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `#check`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Keyword
where
    Builder: DocBuilder,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::text(Query::Check.to_string()).annotate(Annotation::Keyword)
    }
}
