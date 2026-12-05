//! The parsing of the literals: a boolean, a number, a decimal number, a character.

use super::{Parse, Tokens};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{self, Keyword, Token, TokenKind};

// ============================================================================
// Literal
// ============================================================================

/// parse boolean
/// ```ebnf
/// boolean := "true" | "false"
/// ```
pub fn boolean<'tokens, I>() -> impl Parse<'tokens, I, Token<bool>>
where
    I: Tokens<'tokens>,
{
    select! {
        token @ &Token { value: TokenKind::Keyword(Keyword::True), ..} =>
            token.with_value(true),
        token @ &Token { value: TokenKind::Keyword(Keyword::False), ..} =>
            token.with_value(false)
    }
    .labelled("boolean")
}

/// parse number
/// ```ebnf
/// number := NUMBER
/// ```
pub fn number<'tokens, I>() -> impl Parse<'tokens, I, Token<token::Number>>
where
    I: Tokens<'tokens>,
{
    select! {token @ &Token { value: TokenKind::Number(ref n), ..} =>
        token.with_value(n.clone())
    }
    .labelled("number")
}

/// parse decimal
/// ```ebnf
/// decimal := DECIMAL
/// ```
pub fn decimal<'tokens, I>() -> impl Parse<'tokens, I, Token<token::Decimal>>
where
    I: Tokens<'tokens>,
{
    select! {token @ &Token { value: TokenKind::Decimal(ref d), ..} =>
        token.with_value(d.clone())
    }
    .labelled("decimal")
}

/// parse character
/// ```ebnf
/// character := CHAR
/// ```
pub fn character<'tokens, I>() -> impl Parse<'tokens, I, Token<char>>
where
    I: Tokens<'tokens>,
{
    select! {token @ &Token { value: TokenKind::Character(ref c), ..} =>
        token.with_value(*c)
    }
    .labelled("character")
}

/// parse literal
/// ```ebnf
/// literal :=
///   boolean
/// | number
/// | decimal
/// | character
/// ```
pub fn literal<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::Literal>>
where
    I: Tokens<'tokens>,
{
    use pir::expression::literal::Literal;
    choice((
        boolean().map(|token| token.map(Literal::from)),
        number().map(|token| token.map(Literal::from)),
        decimal().map(|token| token.map(Literal::from)),
        character().map(|token| token.map(Literal::from)),
    ))
    .labelled("literal")
}
