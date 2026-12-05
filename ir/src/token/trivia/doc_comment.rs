//! A documentation comment, `(** … *)`: its documentation.

use crate::documentation::Documentation;
use crate::printer::{Annotation, DocBuilder, Pretty};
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
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            DocComment::Raw(content) => RcDoc::text("(**")
                .append(RcDoc::intersperse(
                    content.split('\n').map(RcDoc::text),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text("*)"))
                .annotate(Annotation::Documentation),
            DocComment::Markdown(md) if md.is_empty() => {
                RcDoc::text("(***)").annotate(Annotation::Documentation)
            }
            DocComment::Markdown(md) => RcDoc::text("(** ")
                .append(RcDoc::intersperse(
                    md.lines().into_iter().map(RcDoc::text),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text(" *)"))
                .annotate(Annotation::Documentation),
        }
    }
}
