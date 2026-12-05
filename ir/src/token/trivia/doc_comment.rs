//! A documentation comment, `(** … *)`: its documentation.

use crate::documentation::Documentation;
use crate::printer::{AnnotateDocumentation, DocBuilder, Pretty};
use pretty::RcDoc;

// ============================================================================
// DocComment
// ============================================================================

/// a documentation comment, `(** … *)`, of the definition after it
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocComment {
    /// its text as written between the delimiters: from the lexer
    Raw(String),
    /// its text read as markdown: from the formatting
    Markdown(Documentation),
}

/// the documentation of `text`, as written
impl From<&str> for DocComment {
    fn from(text: &str) -> Self {
        Self::Raw(text.to_string())
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder, Aux> Pretty<Builder, Aux> for DocComment
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            DocComment::Raw(content) => RcDoc::text("(**")
                .append(RcDoc::intersperse(
                    content.split('\n').map(RcDoc::text),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text("*)"))
                .annotate_documentation(),
            DocComment::Markdown(md) if md.is_empty() => {
                RcDoc::text("(***)").annotate_documentation()
            }
            DocComment::Markdown(md) => RcDoc::text("(** ")
                .append(RcDoc::intersperse(
                    md.lines().into_iter().map(RcDoc::text),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text(" *)"))
                .annotate_documentation(),
        }
    }
}
