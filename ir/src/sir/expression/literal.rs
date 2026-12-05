//! The literals of `sir`: a boolean, a character, a number, a number with a point.

use crate::builtin::{Float, Integer};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::token;
use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use pretty::RcDoc;

// ============================================================================
// Numeral
// ============================================================================

/// a value and the type written after it, its suffix (`42u8`, `1.5f32`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeral<V, T> {
    pub value: V,
    pub suffix: Option<T>,
}

/// a literal as the lexer read it: its value and its suffix, not its text
impl<V, W, T> From<token::Numeral<V, T>> for Numeral<W, T>
where
    W: From<V>,
{
    fn from(literal: token::Numeral<V, T>) -> Self {
        Numeral {
            value: literal.value.into(),
            suffix: literal.suffix,
        }
    }
}

/// a number: its value, not negative, and the type written after its digits,
/// its suffix (`42u8`)
pub type Number = Numeral<BigUint, Integer>;

/// a number with a point: its exact value, rounded once its type is known
pub type Decimal = Numeral<BigDecimal, Float>;

// ============================================================================
// Literal
// ============================================================================

/// literal value, its span the one of its expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    /// `true` / `false`
    Bool(bool),
    Number(Number),
    Decimal(Decimal),
    Character(char),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<bool> for Literal {
    fn from(b: bool) -> Literal {
        Literal::Bool(b)
    }
}

/// a number without suffix
impl From<BigUint> for Literal {
    fn from(value: BigUint) -> Literal {
        Literal::Number(Number {
            value,
            suffix: None,
        })
    }
}

/// a number as the lexer read it: its value and its suffix, not its text
impl From<token::Number> for Literal {
    fn from(number: token::Number) -> Literal {
        Literal::Number(number.into())
    }
}

/// a decimal number as the lexer read it: its value and its suffix, not its text
impl From<token::Decimal> for Literal {
    fn from(decimal: token::Decimal) -> Literal {
        Literal::Decimal(decimal.into())
    }
}

impl From<char> for Literal {
    fn from(c: char) -> Literal {
        Literal::Character(c)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Literal
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Literal::Bool(v) => v.pretty(b).annotate_boolean(),
            Literal::Number(Number { value, suffix }) => value
                .pretty(b)
                .append(RcDoc::text(suffix.map_or("", Integer::source_name)))
                .annotate_number(),
            Literal::Decimal(Decimal { value, suffix }) => value
                .pretty(b)
                .append(RcDoc::text(suffix.map_or("", Float::source_name)))
                .annotate_decimal(),
            Literal::Character(c) => c.pretty(b).annotate_character(),
        }
    }
}
