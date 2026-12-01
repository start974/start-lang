use crate::printer::{DocBuilder, Pretty};
use crate::token::printer::Ann;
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
    BlankLines,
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Trivia::Comment(comment) => comment.pretty(b),
            Trivia::DocComment(documentation) => documentation.pretty(b),
            Trivia::BlankLines => Builder::nil(),
        }
    }
}
