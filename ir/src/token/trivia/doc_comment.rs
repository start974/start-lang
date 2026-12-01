use super::comment::delimited;
use crate::printer::{DocBuilder, Pretty};
use crate::sir::Documentation;
use crate::token::printer::Ann;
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

impl DocComment {
    /// as written, or its markdown with a space after `(**` and before `*)`
    /// (`(***)` when empty); annotated by `ann` (shared with `pir`)
    pub fn pretty_as<A>(&self, ann: A) -> RcDoc<'_, A>
    where
        A: Copy,
    {
        match self {
            DocComment::Raw(content) => delimited("(**", content, ann),
            DocComment::Markdown(md) if md.is_empty() => RcDoc::text("(***)").annotate(ann),
            DocComment::Markdown(md) => RcDoc::text("(** ")
                .append(RcDoc::intersperse(
                    md.lines().into_iter().map(RcDoc::text),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text(" *)"))
                .annotate(ann),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for DocComment
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        self.pretty_as(Ann::Documentation)
    }
}
