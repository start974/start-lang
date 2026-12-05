//! The parser: the tokens of a file to its `pir`, one module per part of the
//! grammar.

mod definition;
mod expression;
mod file;
mod literal;
mod main;
mod query;
mod ty;

use chumsky::input::ValueInput;
use chumsky::prelude::*;
use ir::token::{Keyword, Symbol, Token, TokenKind};

pub use file::{file_code, file_sandbox};

// ============================================================================
// Parse
// ============================================================================

/// parser state of chumsky: errors are `Rich` errors on tokens
pub type Extra<'a> = chumsky::extra::Err<chumsky::error::Rich<'a, &'a Token<TokenKind>>>;

/// the tokens a parser reads
pub trait Tokens<'tokens>:
    ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>
{
}

impl<'tokens, I> Tokens<'tokens> for I where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>
{
}

/// a parser of the tokens `I` giving `T`, with the errors of the parser
pub trait Parse<'tokens, I, T>: Parser<'tokens, I, T, Extra<'tokens>>
where
    I: Tokens<'tokens>,
{
}

impl<'tokens, I, T, P> Parse<'tokens, I, T> for P
where
    I: Tokens<'tokens>,
    P: Parser<'tokens, I, T, Extra<'tokens>>,
{
}

// ============================================================================
// Tokens
// ============================================================================

/// a token of `kind`, given as `value`
pub fn kind<'tokens, I, T>(kind: TokenKind, value: T) -> impl Parse<'tokens, I, Token<T>>
where
    I: Tokens<'tokens>,
    T: Clone,
{
    any()
        .filter(move |token: &&Token<TokenKind>| token.value == kind)
        .map(move |token| token.with_value(value.clone()))
}

/// the keyword `keyword`, given as `value`
pub fn keyword<'tokens, I, T>(keyword: Keyword, value: T) -> impl Parse<'tokens, I, Token<T>>
where
    I: Tokens<'tokens>,
    T: Clone,
{
    kind(TokenKind::Keyword(keyword), value)
}

/// the symbol `op`, given as `res`
pub fn symbol<'tokens, I, Op>(op: Symbol, res: Op) -> impl Parse<'tokens, I, Token<Op>>
where
    I: Tokens<'tokens>,
    Op: Clone,
{
    kind(TokenKind::Symbol(op), res)
}

/// parse variable
/// ```ebnf
/// variable := IDENTIFIER
/// ```
pub fn variable<'tokens, I>() -> impl Parse<'tokens, I, Token<String>>
where
    I: Tokens<'tokens>,
{
    select! {token @ &Token { value: TokenKind::Identifier(ref s), ..} =>
            token.with_value(s.clone())
    }
}
