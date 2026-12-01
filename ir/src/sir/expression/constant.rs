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
// Literal
// ============================================================================

/// a value and the type written after it, its suffix (`42u8`, `1.5f32`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Literal<V, T> {
    pub value: V,
    pub suffix: Option<T>,
}

/// a literal as the lexer read it: its value and its suffix, not its text
impl<V, W, T> From<token::Literal<V, T>> for Literal<W, T>
where
    W: From<V>,
{
    fn from(literal: token::Literal<V, T>) -> Self {
        Literal {
            value: literal.value.into(),
            suffix: literal.suffix,
        }
    }
}

/// a number: its value, not negative, and the type written after its digits,
/// its suffix (`42u8`)
pub type Number = Literal<BigUint, Integer>;

/// a number with a point: its exact value, rounded once its type is known
pub type Decimal = Literal<BigDecimal, Float>;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true` / `false`
    Bool(bool),
    Number(Number),
    Decimal(Decimal),
    Character(char),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<bool> for Constant {
    fn from(b: bool) -> Constant {
        Constant::Bool(b)
    }
}

/// a number without suffix
impl From<BigUint> for Constant {
    fn from(value: BigUint) -> Constant {
        Constant::Number(Number {
            value,
            suffix: None,
        })
    }
}

/// a number as the lexer read it: its value and its suffix, not its text
impl From<token::Number> for Constant {
    fn from(number: token::Number) -> Constant {
        Constant::Number(number.into())
    }
}

/// a decimal number as the lexer read it: its value and its suffix, not its text
impl From<token::Decimal> for Constant {
    fn from(decimal: token::Decimal) -> Constant {
        Constant::Decimal(decimal.into())
    }
}

impl From<char> for Constant {
    fn from(c: char) -> Constant {
        Constant::Character(c)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Constant
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Constant::Bool(v) => v.pretty(b).annotate_boolean(),
            Constant::Number(Number { value, suffix }) => value
                .pretty(b)
                .append(RcDoc::text(suffix.map_or("", Integer::source_name)))
                .annotate_number(),
            Constant::Decimal(Decimal { value, suffix }) => value
                .pretty(b)
                .append(RcDoc::text(suffix.map_or("", Float::source_name)))
                .annotate_decimal(),
            Constant::Character(c) => c.pretty(b).annotate_character(),
        }
    }
}
