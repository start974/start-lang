//! The spans of `chumsky`, in `usize`, to and from the `Span` of the IRs, in
//! `u32`.

use chumsky::span::SimpleSpan;
use ir::location::Span;

// ============================================================================
// To a span of the IRs
// ============================================================================

/// `span`, of `chumsky`, as a `Span`
// shortcut: a source of more than 4 GiB panics, an error of the tools if one
// ever is
pub(crate) fn span(span: SimpleSpan) -> Span {
    let at = |pos: usize| u32::try_from(pos).expect("a source of at most 4 GiB");
    Span::new(at(span.start), at(span.end))
}

// ============================================================================
// To a span of chumsky
// ============================================================================

/// `span` as a span of `chumsky`
pub(crate) fn simple(span: Span) -> SimpleSpan {
    // a `u32` always fits in a `usize` on the targets of the tools
    SimpleSpan::from(span.start() as usize..span.end() as usize)
}
