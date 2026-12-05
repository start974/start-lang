//! The parsing of a file: the end of input, a file of code and a sandbox.

use super::definition::{definition, kw_def, kw_type};
use super::main::{kw_main, main};
use super::query::{kw_eval, kw_help, kw_typeof, query};
use super::{Parse, Tokens};
use chumsky::prelude::*;
use ir::location::SourceId;
use ir::pir;
use ir::token::{Token, TokenKind};

// ============================================================================
// End of input
// ============================================================================

/// parse end of input
pub fn end_of_input<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::file::EndOfInput>>
where
    I: Tokens<'tokens>,
{
    use pir::file::EndOfInput;
    select! {token @ &Token { value: TokenKind::EndOfInput, ..} =>
        token.with_value(EndOfInput)
    }
    .labelled("EOI")
}

// ============================================================================
// File
// ============================================================================

/// the items of a file, up to its end; a broken item is skipped up to the next
/// command keyword or the end of input (its error is recorded) and parsing
/// goes on with the next item
fn items<'tokens, I, O>(
    item: impl Parse<'tokens, I, O>,
) -> impl Parse<'tokens, I, (Vec<O>, Token<pir::file::EndOfInput>)>
where
    I: Tokens<'tokens>,
{
    // where the next command starts (not consumed)
    let next = starts_command().or(end_of_input().ignored()).rewind();
    // the broken item is skipped from its first token (its own keyword would
    // end the skip at once), up to the next command
    let skipped = any()
        .ignored()
        .then(any().and_is(next.not()).repeated())
        .map(|_| None);
    // an item is only tried before the end of input
    end_of_input()
        .not()
        .ignore_then(item.map(Some).recover_with(via_parser(skipped)))
        .repeated()
        .collect::<Vec<_>>()
        .map(|items| items.into_iter().flatten().collect())
        .then(end_of_input())
}

/// parse a whole sandbox: its commands and its definitions, in any order
/// ```ebnf
/// file_sandbox := (query | definition)* EOI
/// ```
pub fn file_sandbox<'tokens, I>(source: SourceId) -> impl Parse<'tokens, I, pir::File>
where
    I: Tokens<'tokens>,
{
    let item = choice((
        query().map(pir::Command::from),
        definition().map(pir::Command::from),
    ));
    items(item).map(move |(commands, end)| {
        pir::FileSandbox {
            source: source.clone(),
            commands,
            end: Some(end),
        }
        .into()
    })
}

/// parse a whole file of code: its definitions and its `main`, in any order
/// (a `main` after the first one is an error of the lowering)
/// ```ebnf
/// file_code := (definition | main)* EOI
/// ```
pub fn file_code<'tokens, I>(source: SourceId) -> impl Parse<'tokens, I, pir::File>
where
    I: Tokens<'tokens>,
{
    let item = choice((
        main().map(pir::file::code::Command::from),
        definition().map(pir::file::code::Command::from),
    ));
    items(item).map(move |(commands, end)| {
        pir::FileCode {
            source: source.clone(),
            commands,
            end: Some(end),
        }
        .into()
    })
}

// ============================================================================
// Starts a command
// ============================================================================

/// the keyword that starts a command, of a sandbox or of a file of code
pub fn starts_command<'tokens, I>() -> impl Parse<'tokens, I, ()>
where
    I: Tokens<'tokens>,
{
    choice((
        kw_def().ignored(),
        kw_main().ignored(),
        kw_type().ignored(),
        kw_eval().ignored(),
        kw_typeof().ignored(),
        kw_help().ignored(),
    ))
}
