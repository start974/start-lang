use super::name::identifier;
use super::{Lex, report};
use crate::lexing::error::Custom;
use chumsky::prelude::*;
use ir::token::Symbol;

// ===========================================================================
// Symbol
// ===========================================================================
/// lex an operator
fn operator<'src>() -> impl Lex<'src, Symbol> {
    choice((
        just(":=").to(Symbol::EqDef),
        just(':').to(Symbol::Colon),
        just('(').to(Symbol::LParen),
        just(')').to(Symbol::RParen),
    ))
}

/// lex a command of a sandbox, `#` then its name, one token; another name, or
/// none, is an error (`Custom::UnknownCommand`), the token skipped (`None`)
fn command<'src>() -> impl Lex<'src, Option<Symbol>> {
    just('#')
        .ignore_then(identifier().or_not())
        .validate(|name, e, emitter| {
            let command = name.as_deref().and_then(Symbol::command);
            if command.is_none() {
                report(emitter, e.span(), Custom::UnknownCommand);
            }
            command
        })
}

/// lex a symbol: an operator, or a command (`#` and its name), `None` for an
/// unknown command
pub fn symbol<'src>() -> impl Lex<'src, Option<Symbol>> {
    operator().map(Some).or(command()).labelled("SYMBOL")
}
