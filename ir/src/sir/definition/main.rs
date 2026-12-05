//! The definition of `main`: its documentation, its type as written and its body.

use crate::location::Span;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::{self, Documentation};
use pretty::RcDoc;

// ============================================================================
// Main Definition
// ============================================================================

/// `main : ty := body`, the entry point of a file of code, with the
/// documentation written before it: no name (it is `main`), the type as
/// written (the type checking decides which are fit for `main`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Main {
    pub doc: Option<Documentation>,
    /// the keyword `main`
    pub span: Span,
    pub ty: sir::Type,
    pub body: sir::Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// `main : T := body`
impl<Builder> Pretty<Builder> for Main
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::text("main")
            .annotate(Annotation::Keyword)
            .append(Builder::space())
            .append(RcDoc::text(":").annotate(Annotation::Symbol))
            .append(Builder::space())
            .append(self.ty.pretty(b))
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate(Annotation::Symbol))
            .append(Builder::line().append(self.body.pretty(b).group()).nest(2))
    }
}
