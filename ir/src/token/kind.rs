//! The kind of a token: what the lexer read.

use super::{Command, Keyword};
use num_bigint::BigUint;

/// a number as written: its value, and its text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number {
    pub value: BigUint,
    /// as written, base prefix and `_` kept: `1_000`, `0x2A`
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Keyword(Keyword),
    Command(Command),
    Number(Number),
    Character(char),
    Colon,
    EqDef,
    LParen,
    RParen,
    EndOfInput,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Identifier(s) => write!(f, "{s}"),
            TokenKind::Keyword(keyword) => write!(f, "{keyword}"),
            TokenKind::Command(command) => write!(f, "{command}"),
            TokenKind::Number(n) => write!(f, "{}", n.text),
            TokenKind::Character(c) => write!(f, "'{c}'"),
            TokenKind::Colon => write!(f, ":"),
            TokenKind::EqDef => write!(f, ":="),
            TokenKind::LParen => write!(f, "("),
            TokenKind::RParen => write!(f, ")"),
            TokenKind::EndOfInput => write!(f, "end of input"),
        }
    }
}
