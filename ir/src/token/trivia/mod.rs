//! The trivia: what can be written before a token (comments, blank lines).

use crate::printer::{AnnotateComment, AnnotateDocumentation, DocBuilder, Pretty};
use pretty::RcDoc;

mod comment;
mod doc_comment;

pub use comment::Comment;
pub use doc_comment::DocComment;

// ============================================================================
// Trivia
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
/// what can be written before a token: a comment, a documentation comment, or
/// blank lines
pub enum Trivia {
    Comment(Comment),
    DocComment(DocComment),
    /// the number of blank lines written, at least one
    BlankLines(usize),
}

impl From<Comment> for Trivia {
    fn from(comment: Comment) -> Self {
        Trivia::Comment(comment)
    }
}

impl From<DocComment> for Trivia {
    fn from(doc_comment: DocComment) -> Self {
        Trivia::DocComment(doc_comment)
    }
}

// ============================================================================
// Printing
// ============================================================================

/// a comment or a documentation comment; blank lines are nothing
impl<Builder> Pretty<Builder> for Trivia
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Trivia::Comment(comment) => comment.pretty(b),
            Trivia::DocComment(documentation) => documentation.pretty(b),
            Trivia::BlankLines(_) => Builder::nil(),
        }
    }
}
