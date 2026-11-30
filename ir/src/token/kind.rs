//! The kind of a token: what the lexer read.

use super::{Keyword, Symbol};
use crate::builtin::{Float, Integer};
use num_bigint::BigUint;

/// a number as written: its value, its suffix and its text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number {
    pub value: BigUint,
    /// the integer type written after the digits (`42u8`)
    pub suffix: Option<Integer>,
    /// as written, base prefix and `_` kept: `1_000`, `0x2A`
    pub text: String,
}

/// a number with a point as written (`1.5`, `1_000.25e-3f32`): its text is
/// kept, the value is read once the type is known, so that it is rounded once
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decimal {
    /// the floating-point type written after the number (`1.5f32`)
    pub suffix: Option<Float>,
    /// as written, `_` and suffix kept
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    Symbol(Symbol),
    Number(Number),
    Float(Decimal),
    Character(char),
    EndOfInput,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Identifier(s) => write!(f, "{s}"),
            TokenKind::Keyword(keyword) => write!(f, "{keyword}"),
            TokenKind::Symbol(symbol) => write!(f, "{symbol}"),
            TokenKind::Number(n) => write!(f, "{}", n.text),
            TokenKind::Float(d) => write!(f, "{}", d.text),
            TokenKind::Character(c) => write!(f, "'{c}'"),
            TokenKind::EndOfInput => write!(f, "end of input"),
        }
    }
}
