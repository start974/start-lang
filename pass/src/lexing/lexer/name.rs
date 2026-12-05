//! The names: identifiers and keywords.

use super::Lex;
use chumsky::prelude::*;
use chumsky::text::Char;
use ir::token;

// ============================================================================
// Identifier
// ============================================================================

/// lex identifier defined in
/// [Unicode Standard Annex #31](https://www.unicode.org/reports/tr31/) named `<IDENT>` in ebnf
/// followed by quotes
/// ```ebnf
/// IDENTIFIER := <IDENT> "'"*
/// ```
pub fn identifier<'src>() -> impl Lex<'src, String> {
    text::unicode::ident()
        .then(just('\'').repeated().collect::<String>())
        .map(|(ident, quotes)| format!("{ident}{quotes}"))
        .labelled("IDENTIFIER")
}

// ============================================================================
// Keyword
// ============================================================================
/// lex a keyword: a reserved word, matched whole, never the start of a name
/// (`types`, `def'`): not followed by an IDENTIFIER character or `'`
pub fn keyword<'src>() -> impl Lex<'src, token::Keyword> {
    use token::Keyword;
    let name_goes_on = any().filter(|c: &char| c.is_ident_continue() || *c == '\'');
    choice((
        just("def").to(Keyword::Def),
        just("type").to(Keyword::Type),
        just("main").to(Keyword::Main),
        just("i8").to(Keyword::I8),
        just("i16").to(Keyword::I16),
        just("i32").to(Keyword::I32),
        just("i64").to(Keyword::I64),
        just("i128").to(Keyword::I128),
        just("isize").to(Keyword::Isize),
        just("u8").to(Keyword::U8),
        just("u16").to(Keyword::U16),
        just("u32").to(Keyword::U32),
        just("u64").to(Keyword::U64),
        just("u128").to(Keyword::U128),
        just("usize").to(Keyword::Usize),
        just("f32").to(Keyword::F32),
        just("f64").to(Keyword::F64),
        just("bool").to(Keyword::Bool),
        just("char").to(Keyword::Char),
        just("true").to(Keyword::True),
        just("false").to(Keyword::False),
    ))
    .then_ignore(name_goes_on.not())
    .labelled("KEYWORD")
}
