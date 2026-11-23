use std::cmp::Ordering;

use crate::Integer;

impl Integer {
    /// by sign, then by size (the longer is the larger, the smaller if
    /// negative), then by the bytes from the last: for two numbers of the
    /// same sign and size, the order of the bytes as unsigned is the one of
    /// the numbers, the sign byte included
    pub(crate) fn compare(&self, other: &Integer) -> Ordering {
        let negative = self.is_negative();
        let size = self.size().cmp(&other.size());
        other
            .is_negative()
            .cmp(&negative)
            .then(if negative { size.reverse() } else { size })
            .then_with(|| top_down(self).cmp(top_down(other)))
    }
}

/// the bytes of `x` as unsigned, the last first
fn top_down(x: &Integer) -> impl Iterator<Item = u8> + '_ {
    x.bytes.iter().rev().map(|&b| b as u8)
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
