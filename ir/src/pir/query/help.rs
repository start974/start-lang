//! The `#help` query: its keyword and what it asks about.

use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Query;
use pretty::RcDoc;

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `#help`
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
        RcDoc::text(Query::Help.to_string()).annotate(Annotation::Keyword)
    }
}
