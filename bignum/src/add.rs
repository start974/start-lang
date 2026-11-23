use std::iter::repeat;
use std::ops::Neg;

use crate::Integer;

binary_operator!(Add add +, AddAssign add_assign, |a: &Integer, b: &Integer| {
    sum(limbs(a), limbs(b), false, a.size().max(b.size()) + 1)
});

binary_operator!(Sub sub -, SubAssign sub_assign, |a: &Integer, b: &Integer| {
    // `a - b` is `a + !b + 1`
    sum(limbs(a), limbs(b).map(|limb| !limb), true, a.size().max(b.size()) + 1)
});

impl Neg for &Integer {
    type Output = Integer;

    /// two's complement: invert, add one
    fn neg(self) -> Integer {
        sum(
            repeat(0),
            limbs(self).map(|limb| !limb),
            true,
            self.size() + 1,
        )
    }
}

impl Neg for Integer {
    type Output = Integer;

    fn neg(self) -> Integer {
        -&self
    }
}

/// the limbs of `x`, then its sign forever
fn limbs(x: &Integer) -> impl Iterator<Item = u64> + '_ {
    let fill = if x.is_negative() { 0xFF } else { 0 };
    x.limbs::<u64>()
        .chain(repeat(u64::from_le_bytes([fill; 8])))
}

/// `a + b + carry` for two's complement numbers given by their limbs, in
/// `size` bytes, which must hold the result
fn sum<A, B>(a: A, b: B, mut carry: bool, size: usize) -> Integer
where
    A: Iterator<Item = u64>,
    B: Iterator<Item = u64>,
{
    let mut bytes = Vec::with_capacity(size.next_multiple_of(8));
    for (a, b) in a.zip(b).take(size.div_ceil(8)) {
        let (sum, c1) = a.overflowing_add(b);
        let (sum, c2) = sum.overflowing_add(u64::from(carry));
        carry = c1 || c2;
        bytes.extend(sum.to_le_bytes().map(|byte| byte as i8));
    }
    bytes.truncate(size);
    Integer::from(bytes)
}
