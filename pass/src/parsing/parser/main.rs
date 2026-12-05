//! The parsing of `main` and its definition.

use super::expression::expression;
use super::{Parse, Tokens, keyword, symbol};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{Keyword, Symbol, Token, TokenKind};

// ============================================================================
// Keywords
// ============================================================================

pub(super) fn kw_main<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::definition::main::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Main, ()).map(|token| token.with_value(pir::definition::main::Keyword))
}

// ============================================================================
// Main
// ============================================================================

/// parse what follows `main`: its type is the only `u8`
/// ```ebnf
/// main_definition := ":" "u8" ":=" expression
/// ```
pub fn main_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::MainDefinition>
where
    I: Tokens<'tokens>,
{
    let colon = symbol(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
    let u8 = select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::U8), ..} =>
            token.with_value(pir::ty::Unsigned::U8.into()),
    }
    .labelled("\"u8\"");
    let eq_def = symbol(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    colon
        .then(u8)
        .then(eq_def)
        .then(expression())
        .map(|(((colon, ty), eq_def), body)| pir::MainDefinition {
            colon,
            ty,
            eq_def,
            body,
        })
}

/// parse the `main`, ended by the next command or the end of input
/// ```ebnf
/// main := "main" main_definition
/// ```
pub fn main<'tokens, I>() -> impl Parse<'tokens, I, pir::Main>
where
    I: Tokens<'tokens>,
{
    kw_main()
        .then(main_definition().map(Box::new))
        .map(|(keyword, def)| pir::Main { keyword, def })
        .labelled("main")
}
