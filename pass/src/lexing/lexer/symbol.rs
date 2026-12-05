//! The symbols: `:=`, `:`, `(`, `)`.

use super::Lex;
use chumsky::prelude::*;
use ir::token::Symbol;

// ============================================================================
// Symbol
// ============================================================================
/// lex a symbol: `:=`, `:`, `(`, `)`
pub fn symbol<'src>() -> impl Lex<'src, Symbol> {
    choice((
        just(":=").to(Symbol::EqDef),
        just(':').to(Symbol::Colon),
        just('(').to(Symbol::LParen),
        just(')').to(Symbol::RParen),
    ))
    .labelled("SYMBOL")
}
