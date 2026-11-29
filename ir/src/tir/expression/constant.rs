use crate::builtin::{Type as BuiltinType, Unsigned};
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression: a number is an
/// unsigned integer of a primitive type, the one it was given by the type
/// checking. The `u128` is boxed, so that a constant takes two pointers (the
/// tag and a value of 8 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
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
    pub fn number(number: &BigUint, ty: Unsigned) -> Option<Constant> {
        if !ty.holds(number) {
            return None;
        }
        Some(match ty {
            Unsigned::U8 => Constant::U8(number.try_into().ok()?),
            Unsigned::U16 => Constant::U16(number.try_into().ok()?),
            Unsigned::U32 => Constant::U32(number.try_into().ok()?),
            Unsigned::U64 => Constant::U64(number.try_into().ok()?),
            Unsigned::U128 => Constant::U128(Box::new(number.try_into().ok()?)),
            Unsigned::Usize => Constant::Usize(number.try_into().ok()?),
        })
    }

    /// type of the constant
    pub fn ty(&self) -> BuiltinType {
        match self {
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
