//! The comments and the documentation comments, nested.

use super::{Lex, report};
use crate::lexing::error::Custom;
use chumsky::prelude::*;
use ir::token::{Comment, DocComment, Trivia};

// ============================================================================
// Comment
// ============================================================================
/// lex comment or documentation comment; comments nest, their text is kept
/// as written (nested comments included)
/// ```ebnf
/// COMMENT := "(*" COMMENT_BODY "*)"
/// DOC := "(**" COMMENT_BODY "*)"
/// COMMENT_BODY := (COMMENT | <ANY but "(*" or "*)">)*
/// ```
/// in error (`Custom::CommentNotClosed`, on the outermost "(*"), ends at the
/// end of the file:
/// ```ebnf
/// COMMENT_NOT_CLOSED := "(*" "*"? COMMENT_BODY <END>
/// ```
pub fn comment<'src>() -> impl Lex<'src, Trivia> {
    opening()
        .then(body())
        .then(closing())
        .validate(|((is_doc, text), closed), e, emitter| {
            if !closed {
                let start = SimpleSpan::start(&e.span());
                report(emitter, (start..start + 2).into(), Custom::CommentNotClosed);
            }
            if is_doc {
                DocComment::from(text).into()
            } else {
                Comment::from(text).into()
            }
        })
        .labelled("COMMENT")
}

/// lex `(*` or `(**`: whether it is a documentation
fn opening<'src>() -> impl Lex<'src, bool> {
    just("(*")
        // `(**)` is an empty comment, not a documentation left open
        .ignore_then(just("*").then_ignore(just(")").not()).or_not())
        .map(|opt| opt.is_some())
}

/// lex the text between the delimiters, nested comments included
fn body<'src>() -> impl Lex<'src, &'src str> {
    // a nested comment not closed runs to the end: only the outermost reports it
    recursive(|body| {
        let nested = just("(*")
            .then(body)
            .then(just("*)").ignored().or(end()))
            .ignored();
        let other = any()
            .and_is(just("(*").not())
            .and_is(just("*)").not())
            .ignored();
        nested.or(other).repeated()
    })
    .to_slice()
}

/// lex `*)`, or the end of the source: whether the comment is closed
fn closing<'src>() -> impl Lex<'src, bool> {
    just("*)").to(true).or(end().to(false))
}
