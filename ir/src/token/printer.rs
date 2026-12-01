//! Printing of the tokens: one per line, its kind and its value
//! (`IDENTIFIER(a)`), with the comments and blank lines written around it.
//! Each piece is annotated with what it is (`Ann`); a `Printer` lays it out
//! and gives each annotation its look.

use crate::printer::DocBuilder;
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Pretty, Printer};

/// what a piece of the tokens is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    /// `IDENTIFIER`, `KEYWORD`, `NUMBER`, `CHAR`, `END_OF_INPUT`, and the
    /// parentheses around the value
    Kind,
    Identifier,
    Number,
    Character,
    Operator,
    /// `(* … *)`, the delimiters too
    Comment,
    /// `(** … *)`, the delimiters too
    Documentation,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of the tokens
pub const PLAIN: Plain = crate::printer::Plain::new();

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// the name of a kind (`IDENTIFIER`) or a parenthesis around its value
pub fn kind<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Kind)
}

/// the value of an identifier or a keyword
pub fn identifier<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Identifier)
}

/// a number as written
pub fn number<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Number)
}

/// a character between quotes, escaped
pub fn character_literal<'a, B>(_: &B, c: char) -> Doc<'a>
where
    B: DocBuilder<Annot = Ann>,
{
    B::character(c).annotate(Ann::Character)
}

/// a symbol, between quotes
pub fn operator<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// `NAME(value)`: the kind, its value between parentheses
pub fn tagged<'a>(name: &'static str, value: Doc<'a>) -> Doc<'a> {
    kind(name)
        .append(kind("("))
        .append(value)
        .append(kind(")"))
        .group()
}
