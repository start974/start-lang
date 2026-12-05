//! The trivia around a token: spaces, blank lines and comments.

use super::Lex;
use super::comment::comment;
use crate::lexing::ErrorChumsky;
use chumsky::extra::Err;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline, whitespace};
use ir::token::{Token, TokenKind, Trivia};

// ============================================================================
// Trivia
// ============================================================================
pub trait WithTrivia<'src, T>: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> + Sized {
    /// ```ebnf
    /// trivia(rule) := (BLANK_LINES | WS* COMMENT | WS* DOC)* WS* rule
    /// BLANK_LINES := (INLINE_WS* NEWLINE){2,}   (one blank line less than the newlines)
    /// ```
    fn with_trivia(self) -> impl Lex<'src, Token<T>> {
        let rule_loc =
            self.map_with(move |value, e| (value, crate::common::chumsky_span::span(e.span())));

        leading()
            .then_ignore(whitespace())
            .then(rule_loc)
            .map(move |(items, (value, span))| Token::builder(value, span).items(items).build())
    }
}

impl<'src, T, P> WithTrivia<'src, T> for P where
    P: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> + Sized
{
}

/// the blank lines and the comments written before a token; the spaces and a
/// single newline are not trivia: the formatter only keeps comments and blank
/// lines
pub fn leading<'src>() -> impl Lex<'src, Vec<Trivia>> {
    // a line with only spaces or tabs is blank too
    let lines = inline_whitespace()
        .then(newline())
        .repeated()
        .at_least(2)
        .count()
        .map(|newlines| Trivia::BlankLines(newlines - 1));
    let comment = whitespace().ignore_then(comment());

    lines.or(comment).repeated().collect::<Vec<Trivia>>()
}

/// the comments written after a token on its line
pub fn trailing<'src>() -> impl Lex<'src, Vec<Trivia>> {
    inline_whitespace()
        .ignore_then(comment())
        .repeated()
        .collect::<Vec<Trivia>>()
}

/// `token` with its `trailing` comments
pub fn finish(
    (mut token, trailing): (Token<Option<TokenKind>>, Vec<Trivia>),
) -> Token<Option<TokenKind>> {
    token.set_trailing(trailing);
    token
}
