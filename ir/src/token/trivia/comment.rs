use crate::printer::{DocBuilder, Pretty};
use crate::token::printer::Ann;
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

    /// `(* text *)`: a line of the text on a line of its own; annotated by
    /// `ann` (shared with `pir`)
    pub fn pretty_as<A>(&self, ann: A) -> RcDoc<'_, A>
    where
        A: Copy,
    {
        delimited("(*", &self.0, ann)
    }
}

/// `open` the text as written `*)`, annotated by `ann`; a line of the text on
/// a line of its own
pub(super) fn delimited<'a, A>(open: &'static str, content: &'a str, ann: A) -> RcDoc<'a, A>
where
    A: Copy,
{
    RcDoc::text(open)
        .append(RcDoc::intersperse(
            content.split('\n').map(RcDoc::text),
            RcDoc::hardline(),
        ))
        .append(RcDoc::text("*)"))
        .annotate(ann)
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Comment
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        self.pretty_as(Ann::Comment)
    }
}
