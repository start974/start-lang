//! The `#help` query: its keyword and what it asks about.

use crate::pir::printer::Pretty;
use crate::printer::{AnnotateKeyword, DocBuilder};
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(Query::Help.to_string()).annotate_keyword()
    }
}
