//! The kind of a token: what the lexer read.

use super::{Keyword, Symbol};
use crate::builtin::Unsigned;
use num_bigint::BigUint;

/// a number as written: its value, its suffix and its text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number {
    pub value: BigUint,
    /// the unsigned type written after the digits (`42u8`)
    pub suffix: Option<Unsigned>,
    /// as written, base prefix and `_` kept: `1_000`, `0x2A`
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    Symbol(Symbol),
    Number(Number),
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
            TokenKind::Character(c) => write!(f, "'{c}'"),
            TokenKind::EndOfInput => write!(f, "end of input"),
        }
    }
}
