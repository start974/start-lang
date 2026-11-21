use crate::builtin::UInt;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its type erased but for the size of an integer (`42` is a
/// `U8` or a `U16` as the code says); the `u128` is boxed, as in `UInt`, so
/// that a constant takes 16 bytes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),
    Bool(bool),
    Char(char),
}

macro_rules! from_value {
    ($($ty:ty => $variant:ident),*) => {$(
        impl From<$ty> for Constant {
            fn from(value: $ty) -> Constant {
                Constant::$variant(value)
            }
        }
    )*};
}

from_value!(u8 => U8, u16 => U16, u32 => U32, u64 => U64, usize => Usize, bool => Bool, char => Char);

impl From<u128> for Constant {
    fn from(value: u128) -> Constant {
        Constant::U128(Box::new(value))
    }
}

/// the number in the type it is stored in
impl From<UInt> for Constant {
    fn from(number: UInt) -> Constant {
        match number {
            UInt::U8(v) => v.into(),
            UInt::U16(v) => v.into(),
            UInt::U32(v) => v.into(),
            UInt::U64(v) => v.into(),
            UInt::U128(v) => (*v).into(),
            UInt::Usize(v) => v.into(),
        }
    }
}
