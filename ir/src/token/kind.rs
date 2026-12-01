//! The kind of a token: what the lexer read.

use super::{Keyword, Symbol};
use crate::builtin::{Float, Integer};
use crate::printer::{DocBuilder, Pretty};
use crate::token::printer::{Ann, character_literal, identifier, kind, number, operator, tagged};
use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use pretty::RcDoc;

/// a number as written: its value, the type written after its digits (its
/// suffix) and its text; `Number` for an integer, `Decimal` for a number with
/// a point
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Literal<V, T> {
    pub value: V,
    /// the type written after the digits (`42u8`, `1.5f32`)
    pub suffix: Option<T>,
    /// as written, base prefix, `_` and suffix kept: `1_000`, `0x2A`, `1_0.5f32`
    pub text: String,
}

/// as written
impl<V, T> std::fmt::Display for Literal<V, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

/// an integer as written: its value is exact, a type is given by its suffix
pub type Number = Literal<BigUint, Integer>;

/// a number with a point as written (`1.5`, `1_000.25e-3f32`): its value is
/// exact, rounded once the type is known
pub type Decimal = Literal<BigDecimal, Float>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    Symbol(Symbol),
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            TokenKind::Identifier(s) => tagged("IDENTIFIER", identifier(s.as_str())),
            TokenKind::Keyword(keyword) => tagged("KEYWORD", identifier(keyword.name())),
            TokenKind::Number(n) => tagged("NUMBER", number(n.text.as_str())),
            TokenKind::Decimal(d) => tagged("FLOAT", number(d.text.as_str())),
            TokenKind::Character(c) => tagged("CHAR", character_literal(b, *c)),
            TokenKind::Symbol(_) => operator(format!("\"{self}\"")),
            TokenKind::EndOfInput => kind("END_OF_INPUT"),
        }
    }
}
