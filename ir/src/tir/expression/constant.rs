use crate::builtin::{Integer, Signed, Type as BuiltinType, Unsigned};
use num_bigint::BigInt;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression: a number is an
/// integer of a primitive type, the one it was given by the type checking.
/// The `i128` and `u128` are boxed, so that a constant takes two pointers (the
/// tag and a value of 8 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(Box<i128>),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),
    /// `true`, `false`
    Bool(bool),
    Character(char),
}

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
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}
