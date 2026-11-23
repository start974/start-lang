use std::ops::Not;

use crate::Integer;

impl Integer {
    /// `op` on each byte of the two numbers, the shorter one extended by its
    /// sign: in two's complement it is the operation on the numbers
    pub(crate) fn bytewise<F>(&self, other: &Integer, op: F) -> Integer
    where
        F: Fn(i8, i8) -> i8,
    {
        let fill = |x: &Integer| if x.is_negative() { -1 } else { 0 };
        let both = self.bytes.iter().zip(&other.bytes).map(|(&a, &b)| op(a, b));
        let tail_of_self = self
            .bytes
            .iter()
            .skip(other.size())
            .map(|&a| op(a, fill(other)));
        let tail_of_other = other
            .bytes
            .iter()
            .skip(self.size())
            .map(|&b| op(fill(self), b));
        both.chain(tail_of_self)
            .chain(tail_of_other)
            .collect::<Vec<_>>()
            .into()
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
        self.bytes.iter().map(|b| !b).collect::<Vec<_>>().into()
    }
}

impl Not for Integer {
    type Output = Integer;

    fn not(self) -> Integer {
        !&self
    }
}
