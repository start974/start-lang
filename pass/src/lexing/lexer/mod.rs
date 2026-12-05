//! The lexer: a whole source to its tokens, one module per family of tokens.

mod character;
mod comment;
mod digit;
mod name;
mod number;
mod query;
mod symbol;
mod trivia;

use crate::lexing::ErrorChumsky;
use crate::lexing::error::{Custom, TOKEN};
use character::character;
use chumsky::extra::Err;
use chumsky::input::Emitter as ChumskyEmitter;
use chumsky::prelude::*;
use ir::token::{Token, TokenKind};
use name::{identifier, keyword};
use number::{decimal, number};
use query::query;
use symbol::symbol;
use trivia::{WithTrivia, finish, trailing};

// ============================================================================
// Lex
// ============================================================================

/// a parser of `&str` giving `T`, with the errors of the lexer
pub trait Lex<'src, T>: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> {}

impl<'src, T, P> Lex<'src, T> for P where P: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> {}

/// what a parser reports its errors to
type Emitter<'src> = ChumskyEmitter<ErrorChumsky<'src>>;

/// the error `custom`, at `span`, reported
fn report(emitter: &mut Emitter<'_>, span: SimpleSpan, custom: Custom) {
    emitter.emit(Rich::custom(span, custom.message()));
}

// ============================================================================
// Lexer
// ============================================================================
/// lex a whole source, up to `EndOfInput`;
/// on a bad character, the error is recorded and lexing goes on after it
/// ```ebnf
/// tokens := (trivia(TOKEN) trailing)* trivia(EOI)
/// trailing := (INLINE_WS* COMMENT | INLINE_WS* DOC)*
/// ```
/// the comments written after a token on its line (`trailing`) go before the
/// next one
pub fn lexer<'src>() -> impl Lex<'src, Vec<Token<TokenKind>>> {
    token()
        .repeated()
        .collect::<Vec<_>>()
        .then(end_of_input())
        .map(|(tokens, end)| trailing_before_next(tokens.into_iter().chain([end])))
}

/// the end of the source, with the trivia before it
fn end_of_input<'src>() -> impl Lex<'src, Token<Option<TokenKind>>> {
    end().to(Some(TokenKind::EndOfInput)).with_trivia()
}

/// a token with its trailing comments; a character that starts no token is
/// reported and skipped: a token without value, dropped after
fn token<'src>() -> impl Lex<'src, Token<Option<TokenKind>>> {
    // a token is only tried before the last comments and spaces, so the
    // recovery never reads inside them
    end_of_input().not().ignore_then(
        choice((
            keyword()
                .map(TokenKind::Keyword)
                .or(identifier().map(TokenKind::Identifier))
                .map(Some),
            symbol().map(|symbol| Some(TokenKind::Symbol(symbol))),
            query().map(|query| query.map(TokenKind::Query)),
            decimal().map(|d| Some(TokenKind::Decimal(d))),
            number().map(|n| Some(TokenKind::Number(n))),
            character().map(|c| Some(TokenKind::Character(c))),
        ))
        // a character that starts no token is reported as such
        .labelled(TOKEN)
        .with_trivia()
        .then(trailing())
        .map(finish)
        .recover_with(via_parser(
            any().to(None).with_trivia().then(trailing()).map(finish),
        )),
    )
}

/// `tokens`, where the trailing comments of a token go first in the trivia of
/// the next one; a token skipped (`None`) is dropped, its trivia going to the
/// next one
fn trailing_before_next(
    tokens: impl Iterator<Item = Token<Option<TokenKind>>>,
) -> Vec<Token<TokenKind>> {
    let mut carried = Vec::new();
    tokens
        .filter_map(|mut token| {
            if !carried.is_empty() {
                let leading = carried.drain(..).chain(token.take_leading()).collect();
                token.set_leading(leading);
            }
            let Some(value) = token.value.take() else {
                carried = token.take_leading();
                carried.extend(token.take_trailing());
                return None;
            };
            carried = token.take_trailing();
            Some(token.map(|_| value))
        })
        .collect()
}
