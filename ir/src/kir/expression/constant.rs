use crate::builtin::{Float, Integer, Signed, Type as BuiltinType, Unsigned};
use crate::kir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder,
};
use bigdecimal::BigDecimal;
use num_bigint::{BigInt, BigUint};
use pretty::RcDoc;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression: a boolean, a
/// character, a number, a number with a point.
///
/// A number or a decimal is first read without a type, as `Number` and
/// `Decimal`, then given its type by the inference: an integer of a type
/// (`I8` … `Usize`, the one of its suffix, `42u8`), a floating-point number
/// of a type (`F32`, `F64`, `1.5f32`). The `i128` and `u128` are boxed, so
/// that an integer takes two pointers (the tag and a value of 8 bytes). A
/// floating-point number has no `Eq` (`NaN`): nor has a constant.
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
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

impl Constant {
    /// type of the constant if it is known: the one of a boolean, of a
    /// character, of an integer, of a floating-point number; none for a
    /// `Number` or a `Decimal`, their type is found by the inference
    pub fn ty(&self) -> Option<BuiltinType> {
        Some(match self {
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
            Constant::Number(_) | Constant::Decimal(_) => return None,
            Constant::I8(_) => Signed::I8.into(),
            Constant::I16(_) => Signed::I16.into(),
            Constant::I32(_) => Signed::I32.into(),
            Constant::I64(_) => Signed::I64.into(),
            Constant::I128(_) => Signed::I128.into(),
            Constant::Isize(_) => Signed::Isize.into(),
            Constant::U8(_) => Unsigned::U8.into(),
            Constant::U16(_) => Unsigned::U16.into(),
            Constant::U32(_) => Unsigned::U32.into(),
            Constant::U64(_) => Unsigned::U64.into(),
            Constant::U128(_) => Unsigned::U128.into(),
            Constant::Usize(_) => Unsigned::Usize.into(),
            Constant::F32(_) => Float::F32.into(),
            Constant::F64(_) => Float::F64.into(),
        })
    }
}

// ============================================================================
// Boolean
// ============================================================================

impl From<bool> for Constant {
    fn from(b: bool) -> Constant {
        Constant::Bool(b)
    }
}

// ============================================================================
// Character
// ============================================================================

impl From<char> for Constant {
    fn from(c: char) -> Constant {
        Constant::Character(c)
    }
}

// ============================================================================
// Number
// ============================================================================

impl Constant {
    /// the number `value` in the integer type `ty`, signed or not; none if it
    /// does not fit
    pub fn number(value: &BigInt, ty: Integer) -> Option<Constant> {
        match ty {
            Integer::Signed(ty) => Constant::signed(value, ty),
            // a negative number fits no unsigned type
            Integer::Unsigned(ty) => Constant::unsigned(&value.to_biguint()?, ty),
        }
    }

    /// the number `value` in the signed type `ty`; none if it does not fit
    pub fn signed(value: &BigInt, ty: Signed) -> Option<Constant> {
        Some(match ty {
            Signed::I8 => Constant::I8(value.try_into().ok()?),
            Signed::I16 => Constant::I16(value.try_into().ok()?),
            Signed::I32 => Constant::I32(value.try_into().ok()?),
            Signed::I64 => Constant::I64(value.try_into().ok()?),
            Signed::I128 => Constant::I128(Box::new(value.try_into().ok()?)),
            Signed::Isize => Constant::Isize(value.try_into().ok()?),
        })
    }

    /// the number `value` in the unsigned type `ty`; none if it does not fit
    pub fn unsigned(value: &BigUint, ty: Unsigned) -> Option<Constant> {
        Some(match ty {
            Unsigned::U8 => Constant::U8(value.try_into().ok()?),
            Unsigned::U16 => Constant::U16(value.try_into().ok()?),
            Unsigned::U32 => Constant::U32(value.try_into().ok()?),
            Unsigned::U64 => Constant::U64(value.try_into().ok()?),
            Unsigned::U128 => Constant::U128(Box::new(value.try_into().ok()?)),
            Unsigned::Usize => Constant::Usize(value.try_into().ok()?),
        })
    }
}

/// a number without type
impl From<BigInt> for Constant {
    fn from(value: BigInt) -> Constant {
        Constant::Number(value)
    }
}

// ============================================================================
// Decimal
// ============================================================================

impl Constant {
    /// the number `value` in the floating-point type `ty`, rounded to the
    /// nearest value of the type; none if it is beyond the largest, infinite
    pub fn decimal(value: &BigDecimal, ty: Float) -> Option<Constant> {
        // the text is read by the type, so that it is rounded once
        let text = value.to_string();
        match ty {
            Float::F32 => text
                .parse::<f32>()
                .ok()
                .filter(|f| f.is_finite())
                .map(Constant::F32),
            Float::F64 => text
                .parse::<f64>()
                .ok()
                .filter(|f| f.is_finite())
                .map(Constant::F64),
        }
    }
}

/// a number with a point, without type
impl From<BigDecimal> for Constant {
    fn from(value: BigDecimal) -> Constant {
        Constant::Decimal(value)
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

impl<Builder, Aux> Pretty<Builder, Aux> for Constant
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Constant::Bool(v) => v.pretty(b).annotate_boolean(),
            Constant::Character(c) => c.pretty(b).annotate_character(),
            Constant::Number(n) => n.pretty(b).annotate_number(),
            Constant::I8(n) => number(b, n, "i8"),
            Constant::I16(n) => number(b, n, "i16"),
            Constant::I32(n) => number(b, n, "i32"),
            Constant::I64(n) => number(b, n, "i64"),
            Constant::I128(n) => number(b, n.as_ref(), "i128"),
            Constant::Isize(n) => number(b, n, "isize"),
            Constant::U8(n) => number(b, n, "u8"),
            Constant::U16(n) => number(b, n, "u16"),
            Constant::U32(n) => number(b, n, "u32"),
            Constant::U64(n) => number(b, n, "u64"),
            Constant::U128(n) => number(b, n.as_ref(), "u128"),
            Constant::Usize(n) => number(b, n, "usize"),
            Constant::Decimal(d) => d.pretty(b).annotate_decimal(),
            Constant::F32(n) => decimal(b, n, "f32"),
            Constant::F64(n) => decimal(b, n, "f64"),
        }
    }
}
