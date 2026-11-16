use crate::sir::Documentation;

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
        lines(&self.0)
    }
}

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

/// non-empty lines of `text`, trimmed
fn lines(text: &str) -> Vec<String> {
    text.split('\n')
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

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
