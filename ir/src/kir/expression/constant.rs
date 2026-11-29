use crate::builtin::{Integer, Signed, Type as BuiltinType, Unsigned};
use num_bigint::{BigInt, BigUint};

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression: an integer of a type
/// (the one of its suffix, `42u8`), or a `Number` whose type is not known,
/// found by the inference. The `i128` and `u128` are boxed, so that a constant
/// takes two pointers (the tag and a value of 8 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true`, `false`
    Bool(bool),
    Character(char),
    /// a number without type, negative or not
    Number(BigInt),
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
}

impl Constant {
    /// the number `value` in the integer type `ty`, signed or not; none if it
    /// does not fit
    pub fn number(value: &BigInt, ty: Integer) -> Option<Constant> {
        ty.holds(value).then(|| match ty {
            Integer::Signed(ty) => Constant::signed(value, ty),
            // it holds the number: not negative
            Integer::Unsigned(ty) => Constant::unsigned(value.magnitude(), ty),
        })
    }

    /// the number `value` in the signed type `ty`; panics if it does not fit
    pub fn signed(value: &BigInt, ty: Signed) -> Constant {
        match ty {
            Signed::I8 => Constant::I8(value.try_into().unwrap()),
            Signed::I16 => Constant::I16(value.try_into().unwrap()),
            Signed::I32 => Constant::I32(value.try_into().unwrap()),
            Signed::I64 => Constant::I64(value.try_into().unwrap()),
            Signed::I128 => Constant::I128(Box::new(value.try_into().unwrap())),
            Signed::Isize => Constant::Isize(value.try_into().unwrap()),
        }
    }

    /// the number `value` in the unsigned type `ty`; panics if it does not fit
    pub fn unsigned(value: &BigUint, ty: Unsigned) -> Constant {
        match ty {
            Unsigned::U8 => Constant::U8(value.try_into().unwrap()),
            Unsigned::U16 => Constant::U16(value.try_into().unwrap()),
            Unsigned::U32 => Constant::U32(value.try_into().unwrap()),
            Unsigned::U64 => Constant::U64(value.try_into().unwrap()),
            Unsigned::U128 => Constant::U128(Box::new(value.try_into().unwrap())),
            Unsigned::Usize => Constant::Usize(value.try_into().unwrap()),
        }
    }

    /// type of the constant if it is known: the one of a boolean, of a
    /// character, of an integer; none for a `Number`, its type is found by the
    /// inference
    pub fn ty(&self) -> Option<BuiltinType> {
        Some(match self {
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
            Constant::Number(_) => return None,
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
        })
    }
}

impl From<bool> for Constant {
    fn from(b: bool) -> Constant {
        Constant::Bool(b)
    }
}

impl From<char> for Constant {
    fn from(c: char) -> Constant {
        Constant::Character(c)
    }
}

/// a number without type
impl From<BigInt> for Constant {
    fn from(value: BigInt) -> Constant {
        Constant::Number(value)
    }
}
