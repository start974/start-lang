//! The literals of `tir`: a boolean, a character, a number, a number with a point.

use crate::builtin::{Float, Integer, Signed, Type as BuiltinType, Unsigned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder, Pretty,
};
use num_bigint::BigInt;
use pretty::RcDoc;

// ============================================================================
// Literal
// ============================================================================

/// literal value, its span the one of its expression: a number is an
/// integer or a floating-point number of a primitive type, the one it was
/// given by the type checking. The `i128` and `u128` are boxed, so that a
/// literal takes two pointers (the tag and a value of 8 bytes). A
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
    /// a signed integer of 8 bits
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(Box<i128>),
    /// a signed integer of the size of a pointer
    Isize(isize),
    /// an unsigned integer of 8 bits
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    /// an unsigned integer of the size of a pointer
    Usize(usize),

    // ---- decimal
    /// a floating-point number of 32 bits
    F32(f32),
    /// a floating-point number of 64 bits
    F64(f64),
}

impl Literal {
    /// type of the literal
    pub fn ty(&self) -> BuiltinType {
        match self {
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
            Literal::Bool(_) => BuiltinType::Bool,
            Literal::Character(_) => BuiltinType::Char,
        }
    }
}

// ============================================================================
// Number
// ============================================================================

impl Literal {
    /// the number `number` in the type `ty`; none if it does not fit
    pub fn number(number: &BigInt, ty: Integer) -> Option<Literal> {
        if !ty.holds(number) {
            return None;
        }
        Some(match ty {
            Integer::Signed(Signed::I8) => Literal::I8(number.try_into().ok()?),
            Integer::Signed(Signed::I16) => Literal::I16(number.try_into().ok()?),
            Integer::Signed(Signed::I32) => Literal::I32(number.try_into().ok()?),
            Integer::Signed(Signed::I64) => Literal::I64(number.try_into().ok()?),
            Integer::Signed(Signed::I128) => Literal::I128(Box::new(number.try_into().ok()?)),
            Integer::Signed(Signed::Isize) => Literal::Isize(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U8) => Literal::U8(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U16) => Literal::U16(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U32) => Literal::U32(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U64) => Literal::U64(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U128) => Literal::U128(Box::new(number.try_into().ok()?)),
            Integer::Unsigned(Unsigned::Usize) => Literal::Usize(number.try_into().ok()?),
        })
    }
}

// ============================================================================
// Printing
// ============================================================================

/// each kind of literal annotated by the one of its kind, by the annotations
/// of the IR that prints it (`tir`, `lir`). A number is written as the builder
/// `b` wants it
impl<B, Aux> Pretty<B, Aux> for Literal
where
    B: DocBuilder<Aux>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateBoolean<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateNumber<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateDecimal<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateCharacter<'x, B::Annot>,
{
    fn pretty(&self, b: &B) -> RcDoc<'_, B::Annot> {
        match self {
            Literal::Bool(v) => v.pretty(b).annotate_boolean(),
            Literal::I8(n) => n.pretty(b).annotate_number(),
            Literal::I16(n) => n.pretty(b).annotate_number(),
            Literal::I32(n) => n.pretty(b).annotate_number(),
            Literal::I64(n) => n.pretty(b).annotate_number(),
            Literal::I128(n) => n.pretty(b).annotate_number(),
            Literal::Isize(n) => n.pretty(b).annotate_number(),
            Literal::U8(n) => n.pretty(b).annotate_number(),
            Literal::U16(n) => n.pretty(b).annotate_number(),
            Literal::U32(n) => n.pretty(b).annotate_number(),
            Literal::U64(n) => n.pretty(b).annotate_number(),
            Literal::U128(n) => n.pretty(b).annotate_number(),
            Literal::Usize(n) => n.pretty(b).annotate_number(),
            Literal::F32(n) => n.pretty(b).annotate_decimal(),
            Literal::F64(n) => n.pretty(b).annotate_decimal(),
            Literal::Character(c) => c.pretty(b).annotate_character(),
        }
    }
}
