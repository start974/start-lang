use std::ops::Not;

use crate::Integer;
use crate::bytes::from_unsigned;

impl Integer {
    /// `op` on each byte of the two numbers, extended to the same size: in
    /// two's complement it is the operation on the numbers
    pub(crate) fn bytewise<F>(&self, other: &Integer, op: F) -> Integer
    where
        F: Fn(u8, u8) -> u8,
    {
        let n = self.size().max(other.size());
        let bytes = self.extended(n).into_iter().zip(other.extended(n));
        from_unsigned(bytes.map(|(a, b)| op(a, b)).collect())
    }
}

binary_operator!(
    BitAnd bitand &,
    BitAndAssign bitand_assign,
    |a: &Integer, b: &Integer| a.bytewise(b, |x, y| x & y)
);

binary_operator!(
    BitOr bitor |,
    BitOrAssign bitor_assign,
    |a: &Integer, b: &Integer| a.bytewise(b, |x, y| x | y)
);

binary_operator!(
    BitXor bitxor ^,
    BitXorAssign bitxor_assign,
    |a: &Integer, b: &Integer| a.bytewise(b, |x, y| x ^ y)
);

impl Not for &Integer {
    type Output = Integer;

    fn not(self) -> Integer {
        from_unsigned(self.extended(self.size()).into_iter().map(|b| !b).collect())
    }
}

impl Not for Integer {
    type Output = Integer;

    fn not(self) -> Integer {
        !&self
    }
}
