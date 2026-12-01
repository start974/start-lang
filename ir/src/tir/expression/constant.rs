use crate::builtin::{Float, Integer, Signed, Type as BuiltinType, Unsigned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder, Pretty,
};
use num_bigint::BigInt;
use pretty::RcDoc;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression: a number is an
/// integer or a floating-point number of a primitive type, the one it was
/// given by the type checking. The `i128` and `u128` are boxed, so that a
/// constant takes two pointers (the tag and a value of 8 bytes). A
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

impl Constant {
    /// type of the constant
    pub fn ty(&self) -> BuiltinType {
        match self {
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
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}

// ============================================================================
// Number
// ============================================================================

impl Constant {
    /// the number `number` in the type `ty`; none if it does not fit
    pub fn number(number: &BigInt, ty: Integer) -> Option<Constant> {
        if !ty.holds(number) {
            return None;
        }
        Some(match ty {
            Integer::Signed(Signed::I8) => Constant::I8(number.try_into().ok()?),
            Integer::Signed(Signed::I16) => Constant::I16(number.try_into().ok()?),
            Integer::Signed(Signed::I32) => Constant::I32(number.try_into().ok()?),
            Integer::Signed(Signed::I64) => Constant::I64(number.try_into().ok()?),
            Integer::Signed(Signed::I128) => Constant::I128(Box::new(number.try_into().ok()?)),
            Integer::Signed(Signed::Isize) => Constant::Isize(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U8) => Constant::U8(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U16) => Constant::U16(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U32) => Constant::U32(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U64) => Constant::U64(number.try_into().ok()?),
            Integer::Unsigned(Unsigned::U128) => Constant::U128(Box::new(number.try_into().ok()?)),
            Integer::Unsigned(Unsigned::Usize) => Constant::Usize(number.try_into().ok()?),
        })
    }
}

// ============================================================================
// Printing
// ============================================================================

/// each kind of constant annotated by the one of its kind, by the annotations
/// of the IR that prints it (`tir`, `lir`). A number is written as the builder
/// `b` wants it
impl<B, Aux> Pretty<B, Aux> for Constant
where
    B: DocBuilder<Aux>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateBoolean<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateNumber<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateDecimal<'x, B::Annot>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateCharacter<'x, B::Annot>,
{
    fn pretty(&self, b: &B) -> RcDoc<'_, B::Annot> {
        match self {
            Constant::Bool(v) => v.pretty(b).annotate_boolean(),
            Constant::I8(n) => n.pretty(b).annotate_number(),
            Constant::I16(n) => n.pretty(b).annotate_number(),
            Constant::I32(n) => n.pretty(b).annotate_number(),
            Constant::I64(n) => n.pretty(b).annotate_number(),
            Constant::I128(n) => n.pretty(b).annotate_number(),
            Constant::Isize(n) => n.pretty(b).annotate_number(),
            Constant::U8(n) => n.pretty(b).annotate_number(),
            Constant::U16(n) => n.pretty(b).annotate_number(),
            Constant::U32(n) => n.pretty(b).annotate_number(),
            Constant::U64(n) => n.pretty(b).annotate_number(),
            Constant::U128(n) => n.pretty(b).annotate_number(),
            Constant::Usize(n) => n.pretty(b).annotate_number(),
            Constant::F32(n) => n.pretty(b).annotate_decimal(),
            Constant::F64(n) => n.pretty(b).annotate_decimal(),
            Constant::Character(c) => c.pretty(b).annotate_character(),
        }
    }
}
