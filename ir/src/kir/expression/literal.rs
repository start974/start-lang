//! The literals: a boolean, a character, a number, a number with a point.

use crate::builtin::{Float, Integer, Signed, Type as BuiltinType, Unsigned};
use crate::kir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder,
};
use bigdecimal::BigDecimal;
use num_bigint::{BigInt, BigUint};
use pretty::RcDoc;

// ============================================================================
// Literal
// ============================================================================

/// literal value, its span the one of its expression: a boolean, a
/// character, a number, a number with a point.
///
/// A number or a decimal is first read without a type, as `Number` and
/// `Decimal`, then given its type by the inference: an integer of a type
/// (`I8` … `Usize`, the one of its suffix, `42u8`), a floating-point number
/// of a type (`F32`, `F64`, `1.5f32`). The `i128` and `u128` are boxed, so
/// that an integer takes two pointers (the tag and a value of 8 bytes). A
/// floating-point number has no `Eq` (`NaN`): nor has a literal.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    // ---- boolean
    /// `true`, `false`
    Bool(bool),

    // ---- character
    /// a character between quotes, `'a'`
    Character(char),

    // ---- number
    /// a number without type, negative or not: its exact value, any size
    Number(BigInt),
    /// a signed integer
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(Box<i128>),
    Isize(isize),
    /// an unsigned integer
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),

    // ---- decimal
    /// a number with a point, without type: its exact value, any size
    Decimal(BigDecimal),
    /// a floating-point number
    F32(f32),
    F64(f64),
}

impl Literal {
    /// type of the literal if it is known: the one of a boolean, of a
    /// character, of an integer, of a floating-point number; none for a
    /// `Number` or a `Decimal`, their type is found by the inference
    pub fn ty(&self) -> Option<BuiltinType> {
        Some(match self {
            Literal::Bool(_) => BuiltinType::Bool,
            Literal::Character(_) => BuiltinType::Char,
            Literal::Number(_) | Literal::Decimal(_) => return None,
            Literal::I8(_) => Signed::I8.into(),
            Literal::I16(_) => Signed::I16.into(),
            Literal::I32(_) => Signed::I32.into(),
            Literal::I64(_) => Signed::I64.into(),
            Literal::I128(_) => Signed::I128.into(),
            Literal::Isize(_) => Signed::Isize.into(),
            Literal::U8(_) => Unsigned::U8.into(),
            Literal::U16(_) => Unsigned::U16.into(),
            Literal::U32(_) => Unsigned::U32.into(),
            Literal::U64(_) => Unsigned::U64.into(),
            Literal::U128(_) => Unsigned::U128.into(),
            Literal::Usize(_) => Unsigned::Usize.into(),
            Literal::F32(_) => Float::F32.into(),
            Literal::F64(_) => Float::F64.into(),
        })
    }
}

// ============================================================================
// Boolean
// ============================================================================

impl From<bool> for Literal {
    fn from(b: bool) -> Literal {
        Literal::Bool(b)
    }
}

// ============================================================================
// Character
// ============================================================================

impl From<char> for Literal {
    fn from(c: char) -> Literal {
        Literal::Character(c)
    }
}

// ============================================================================
// Number
// ============================================================================

impl Literal {
    /// the number `value` in the integer type `ty`, signed or not; none if it
    /// does not fit
    pub fn number(value: &BigInt, ty: Integer) -> Option<Literal> {
        match ty {
            Integer::Signed(ty) => Literal::signed(value, ty),
            // a negative number fits no unsigned type
            Integer::Unsigned(ty) => Literal::unsigned(&value.to_biguint()?, ty),
        }
    }

    /// the number `value` in the signed type `ty`; none if it does not fit
    pub fn signed(value: &BigInt, ty: Signed) -> Option<Literal> {
        Some(match ty {
            Signed::I8 => Literal::I8(value.try_into().ok()?),
            Signed::I16 => Literal::I16(value.try_into().ok()?),
            Signed::I32 => Literal::I32(value.try_into().ok()?),
            Signed::I64 => Literal::I64(value.try_into().ok()?),
            Signed::I128 => Literal::I128(Box::new(value.try_into().ok()?)),
            Signed::Isize => Literal::Isize(value.try_into().ok()?),
        })
    }

    /// the number `value` in the unsigned type `ty`; none if it does not fit
    pub fn unsigned(value: &BigUint, ty: Unsigned) -> Option<Literal> {
        Some(match ty {
            Unsigned::U8 => Literal::U8(value.try_into().ok()?),
            Unsigned::U16 => Literal::U16(value.try_into().ok()?),
            Unsigned::U32 => Literal::U32(value.try_into().ok()?),
            Unsigned::U64 => Literal::U64(value.try_into().ok()?),
            Unsigned::U128 => Literal::U128(Box::new(value.try_into().ok()?)),
            Unsigned::Usize => Literal::Usize(value.try_into().ok()?),
        })
    }
}

/// a number without type
impl From<BigInt> for Literal {
    fn from(value: BigInt) -> Literal {
        Literal::Number(value)
    }
}

// ============================================================================
// Decimal
// ============================================================================

impl Literal {
    /// the number `value` in the floating-point type `ty`, rounded to the
    /// nearest value of the type; none if it is beyond the largest, infinite
    pub fn decimal(value: &BigDecimal, ty: Float) -> Option<Literal> {
        // the text is read by the type, so that it is rounded once
        let text = value.to_string();
        match ty {
            Float::F32 => text
                .parse::<f32>()
                .ok()
                .filter(|f| f.is_finite())
                .map(Literal::F32),
            Float::F64 => text
                .parse::<f64>()
                .ok()
                .filter(|f| f.is_finite())
                .map(Literal::F64),
        }
    }
}

/// a number with a point, without type
impl From<BigDecimal> for Literal {
    fn from(value: BigDecimal) -> Literal {
        Literal::Decimal(value)
    }
}

// ============================================================================
// Printing
// ============================================================================

/// an integer, its digits as the builder `b` wants them, then the type it is
/// written in (`i8`), annotated as a whole
fn number<'a, B, Aux, V>(b: &B, value: &'a V, suffix: &'static str) -> RcDoc<'a, B::Annot>
where
    B: DocBuilder<Aux>,
    V: Pretty<B, Aux>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateNumber<'x, B::Annot>,
{
    value
        .pretty(b)
        .append(RcDoc::text(suffix))
        .annotate_number()
}

/// a floating-point number, its digits as the builder `b` wants them, then
/// the type it is written in (`f32`), annotated as a whole
fn decimal<'a, B, Aux, V>(b: &B, value: &'a V, suffix: &'static str) -> RcDoc<'a, B::Annot>
where
    B: DocBuilder<Aux>,
    V: Pretty<B, Aux>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateDecimal<'x, B::Annot>,
{
    value
        .pretty(b)
        .append(RcDoc::text(suffix))
        .annotate_decimal()
}

impl<Builder, Aux> Pretty<Builder, Aux> for Literal
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Literal::Bool(v) => v.pretty(b).annotate_boolean(),
            Literal::Character(c) => c.pretty(b).annotate_character(),
            Literal::Number(n) => n.pretty(b).annotate_number(),
            Literal::I8(n) => number(b, n, "i8"),
            Literal::I16(n) => number(b, n, "i16"),
            Literal::I32(n) => number(b, n, "i32"),
            Literal::I64(n) => number(b, n, "i64"),
            Literal::I128(n) => number(b, n.as_ref(), "i128"),
            Literal::Isize(n) => number(b, n, "isize"),
            Literal::U8(n) => number(b, n, "u8"),
            Literal::U16(n) => number(b, n, "u16"),
            Literal::U32(n) => number(b, n, "u32"),
            Literal::U64(n) => number(b, n, "u64"),
            Literal::U128(n) => number(b, n.as_ref(), "u128"),
            Literal::Usize(n) => number(b, n, "usize"),
            Literal::Decimal(d) => d.pretty(b).annotate_decimal(),
            Literal::F32(n) => decimal(b, n, "f32"),
            Literal::F64(n) => decimal(b, n, "f64"),
        }
    }
}
