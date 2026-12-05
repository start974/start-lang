//! `Pretty`: what a node implements to build its annotated document.

use super::{Annotation, DocBuilder};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Pretty
// ============================================================================

/// builds the annotated document of a part of an IR, with the `DocBuilder` of
/// the printer: the text, the spaces and the numbers, as the printer wants
/// them, its pieces annotated with `Annotation`. A node that prints a use by its name
/// builds for the builders that carry the names of the program (`Aux = &N`,
/// `DocBuilder::with_aux` gives them)
pub trait Pretty<Builder, Aux = ()>
where
    Builder: DocBuilder<Aux>,
{
    /// the document of `self`, built by `builder`
    fn pretty(&self, builder: &Builder) -> RcDoc<'_, Annotation>;
}

// ============================================================================
// Keyword
// ============================================================================

/// a keyword and what follows it, as one group: the comments before the
/// keyword are out of the group, the break after them is a line break
pub(crate) fn keyworded<'a, K, Builder>(
    keyword: &'a Token<K>,
    content: RcDoc<'a, Annotation>,
    b: &Builder,
) -> RcDoc<'a, Annotation>
where
    K: Pretty<Builder>,
    Builder: DocBuilder,
{
    keyword.pretty_leading(b).append(
        keyword
            .value
            .pretty(b)
            .append(keyword.pretty_trailing(b))
            .append(Builder::softline())
            .append(content.nest(2))
            .group(),
    )
}
