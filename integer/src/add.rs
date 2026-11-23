use std::ops::Neg;

use crate::Integer;
use crate::bytes::from_unsigned;

fn add_integers(a: &Integer, b: &Integer) -> Integer {
    let n = a.size().max(b.size()) + 1; // room for the carry
    from_unsigned(wrapping_add(&a.extended(n), &b.extended(n)))
}

binary_operator!(Add add +, AddAssign add_assign, add_integers);

binary_operator!(Sub sub -, SubAssign sub_assign, |a: &Integer, b: &Integer| a + &-b);

impl Neg for &Integer {
    type Output = Integer;

    /// two's complement: invert, add one
    fn neg(self) -> Integer {
        let inverted = self.extended(self.size() + 1).into_iter().map(|b| !b);
        &from_unsigned(inverted.collect()) + &Integer::from(1u8)
    }
}

impl Neg for Integer {
    type Output = Integer;

    fn neg(self) -> Integer {
        -&self
    }
}

/// `a + b` for two's complement numbers of the same size, without the carry
/// out
pub(crate) fn wrapping_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut carry = false;
    let sum = a.iter().zip(b).map(|(&a, &b)| {
        let (sum, c1) = a.overflowing_add(b);
        let (sum, c2) = sum.overflowing_add(u8::from(carry));
        carry = c1 || c2;
        sum
    });
    sum.collect()
}
