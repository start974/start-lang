use std::cmp::Ordering;

use crate::Integer;

impl Integer {
    /// by sign, then by size (the longer is the larger, the smaller if
    /// negative), then by the bytes from the last: the sign byte, then
    /// unsigned ones
    pub(crate) fn compare(&self, other: &Integer) -> Ordering {
        let key = |x: &Integer| {
            let len = x.size() as isize * if x.is_negative() { -1 } else { 1 };
            let bytes = x.bytes.iter().rev().enumerate().map(|(i, &b)| {
                if i == 0 {
                    i16::from(b)
                } else {
                    i16::from(b as u8)
                }
            });
            (!x.is_negative(), len, bytes.collect::<Vec<_>>())
        };
        key(self).cmp(&key(other))
    }
}

impl Ord for Integer {
    fn cmp(&self, other: &Integer) -> Ordering {
        self.compare(other)
    }
}

impl PartialOrd for Integer {
    fn partial_cmp(&self, other: &Integer) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `==` and `<` between an `Integer` and each of the primitive integer types
macro_rules! primitive_comparison {
    ($($t:ident)*) => {$(
        impl PartialEq<$t> for Integer {
            fn eq(&self, other: &$t) -> bool {
                self.compare(&Integer::from(*other)).is_eq()
            }
        }

        impl PartialOrd<$t> for Integer {
            fn partial_cmp(&self, other: &$t) -> Option<Ordering> {
                Some(self.compare(&Integer::from(*other)))
            }
        }
    )*};
}

primitive_comparison!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);
