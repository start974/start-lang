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

/// lex a query of a sandbox, `#` then its name, one token; another name, or
/// none, is an error (`Custom::UnknownQuery`), the token skipped (`None`)
fn query<'src>() -> impl Lex<'src, Option<Symbol>> {
    just('#')
        .ignore_then(identifier().or_not())
        .validate(|name, e, emitter| {
            let query = name.as_deref().and_then(Symbol::query);
            if query.is_none() {
                report(emitter, e.span(), Custom::UnknownQuery);
            }
            query
        })
}

/// lex a symbol: an operator, or a query (`#` and its name), `None` for an
/// unknown query
pub fn symbol<'src>() -> impl Lex<'src, Option<Symbol>> {
    operator().map(Some).or(query()).labelled("SYMBOL")
}
