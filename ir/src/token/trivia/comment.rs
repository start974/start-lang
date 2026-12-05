//! A comment, `(* … *)`: its text as written between the delimiters.

use crate::printer::{AnnotateComment, DocBuilder, Pretty};
use pretty::RcDoc;

// ============================================================================
// Comment
// ============================================================================

/// a comment, `(* … *)`: its text as written between the delimiters
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment(pub String);

/// the comment of `text`, as written
impl From<&str> for Comment {
    fn from(text: &str) -> Self {
        Self(text.to_string())
    }
}

impl Comment {
    /// its non-empty lines, trimmed
    pub fn lines(&self) -> Vec<String> {
        self.0
            .split('\n')
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder, Aux> Pretty<Builder, Aux> for Comment
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateComment<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("(*")
            .append(RcDoc::intersperse(
                self.0.split('\n').map(RcDoc::text),
                RcDoc::hardline(),
            ))
            .append(RcDoc::text("*)"))
            .annotate_comment()
    }
}
