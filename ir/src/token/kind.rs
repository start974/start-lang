//! The kind of a token: what the lexer read.

use super::{Keyword, Query, Symbol};
use crate::builtin::{Float, Integer};
use crate::printer::{
    AnnotateCharacter, AnnotateIdentifier, AnnotateKeyword, AnnotateKind, AnnotateNumber,
    AnnotateSymbol, DocBuilder, Pretty,
};
use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use pretty::RcDoc;

/// a number as written: its value, the type written after its digits (its
/// suffix) and its text; `Number` for an integer, `Decimal` for a number with
/// a point
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeral<V, T> {
    pub value: V,
    /// the type written after the digits (`42u8`, `1.5f32`)
    pub suffix: Option<T>,
    /// as written, base prefix, `_` and suffix kept: `1_000`, `0x2A`, `1_0.5f32`
    pub text: String,
}

/// as written
impl<V, T> std::fmt::Display for Numeral<V, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

/// its text as written, annotated as a number
impl<V, T, Builder> Pretty<Builder> for Numeral<V, T>
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateNumber<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.text.as_str()).annotate_number()
    }
}

/// an integer as written: its value is exact, a type is given by its suffix
pub type Number = Numeral<BigUint, Integer>;

/// a number with a point as written (`1.5`, `1_000.25e-3f32`): its value is
/// exact, rounded once the type is known
pub type Decimal = Numeral<BigDecimal, Float>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    Symbol(Symbol),
    Query(Query),
    Number(Number),
    Decimal(Decimal),
    Character(char),
    EndOfInput,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Identifier(s) => write!(f, "{s}"),
            TokenKind::Keyword(keyword) => write!(f, "{keyword}"),
            TokenKind::Symbol(symbol) => write!(f, "{symbol}"),
            TokenKind::Query(query) => write!(f, "{query}"),
            TokenKind::Number(n) => write!(f, "{n}"),
            TokenKind::Decimal(d) => write!(f, "{d}"),
            TokenKind::Character(c) => write!(f, "'{c}'"),
            TokenKind::EndOfInput => write!(f, "end of input"),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// the kind, its value between parentheses
impl<Builder> Pretty<Builder> for TokenKind
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKind<'x, Builder::Annot>
        + AnnotateIdentifier<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let (name, value) = match self {
            TokenKind::Identifier(s) => {
                ("IDENTIFIER", RcDoc::text(s.as_str()).annotate_identifier())
            }
            TokenKind::Keyword(keyword) => {
                ("KEYWORD", RcDoc::text(keyword.name()).annotate_identifier())
            }
            TokenKind::Number(n) => ("NUMBER", n.pretty(b)),
            TokenKind::Decimal(d) => ("FLOAT", d.pretty(b)),
            TokenKind::Character(c) => ("CHAR", c.pretty(b).annotate_character()),
            TokenKind::Symbol(_) => return RcDoc::text(format!("\"{self}\"")).annotate_symbol(),
            TokenKind::Query(_) => return RcDoc::text(format!("\"{self}\"")).annotate_keyword(),
            TokenKind::EndOfInput => return RcDoc::text("END_OF_INPUT").annotate_kind(),
        };
        RcDoc::text(name)
            .annotate_kind()
            .append(RcDoc::text("(").annotate_kind())
            .append(value)
            .append(RcDoc::text(")").annotate_kind())
            .group()
    }
}
