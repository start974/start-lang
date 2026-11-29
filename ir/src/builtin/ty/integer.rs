use super::{Signed, Type, Unsigned};
use num_bigint::BigInt;

/// an integer type, signed or not: the type a number can be written in
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Integer {
    Signed(Signed),
    Unsigned(Unsigned),
}

impl Integer {
    /// every integer type
    pub const ALL: [Integer; 12] = [
        Integer::Signed(Signed::I8),
        Integer::Signed(Signed::I16),
        Integer::Signed(Signed::I32),
        Integer::Signed(Signed::I64),
        Integer::Signed(Signed::I128),
        Integer::Signed(Signed::Isize),
        Integer::Unsigned(Unsigned::U8),
        Integer::Unsigned(Unsigned::U16),
        Integer::Unsigned(Unsigned::U32),
        Integer::Unsigned(Unsigned::U64),
        Integer::Unsigned(Unsigned::U128),
        Integer::Unsigned(Unsigned::Usize),
    ];

    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Integer::Signed(signed) => signed.source_name(),
            Integer::Unsigned(unsigned) => unsigned.source_name(),
        }
    }

    /// the type of a number without suffix: the smallest of `u8` … `u128` that
    /// holds it if it is not negative, else the smallest of `i8` … `i128`;
    /// none if no type holds it
    pub fn smallest(value: &BigInt) -> Option<Integer> {
        match value.to_biguint() {
            Some(n) => Unsigned::smallest(&n).map(Integer::Unsigned),
            None => Signed::smallest(value).map(Integer::Signed),
        }
    }

    /// the smallest value of the type (for `isize`, the one of the host)
    pub fn min(self) -> i128 {
        match self {
            Integer::Signed(signed) => signed.min(),
            Integer::Unsigned(_) => 0,
        }
    }

    /// the largest value of the type (for `isize` and `usize`, the one of the host)
    pub fn max(self) -> u128 {
        match self {
            Integer::Signed(signed) => signed.max() as u128,
            Integer::Unsigned(unsigned) => unsigned.max(),
        }
    }

    /// whether `value` fits the type: a negative number fits no unsigned one
    pub fn holds(self, value: &BigInt) -> bool {
        match self {
            Integer::Signed(signed) => signed.holds(value),
            Integer::Unsigned(unsigned) => value.to_biguint().is_some_and(|n| unsigned.holds(&n)),
        }
    }
}

impl From<Signed> for Integer {
    fn from(signed: Signed) -> Integer {
        Integer::Signed(signed)
    }
}

impl From<Unsigned> for Integer {
    fn from(unsigned: Unsigned) -> Integer {
        Integer::Unsigned(unsigned)
    }
}

impl From<Integer> for Type {
    fn from(integer: Integer) -> Type {
        match integer {
            Integer::Signed(signed) => Type::Signed(signed),
            Integer::Unsigned(unsigned) => Type::Unsigned(unsigned),
        }
    }
}
