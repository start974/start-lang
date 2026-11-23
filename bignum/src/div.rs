use crate::Integer;
use crate::bytes::trimmed;
use crate::limb::trim;

binary_operator!(Div div /, DivAssign div_assign, |a: &Integer, b: &Integer| a.div_rem(b).0);

binary_operator!(Rem rem %, RemAssign rem_assign, |a: &Integer, b: &Integer| a.div_rem(b).1);

/// below this size (in bytes) of the quotient, the long division is faster
/// than the Newton iteration (measured: Newton wins from about 100 kB, that
/// is 200 000 digits)
const NEWTON_THRESHOLD: usize = 100_000;

impl Integer {
    /// the quotient and the remainder, rounded towards zero (the remainder
    /// has the sign of `self`, as for the primitive types); panics if
    /// `other` is zero
    pub fn div_rem(&self, other: &Integer) -> (Integer, Integer) {
        assert!(!other.is_zero(), "division by zero");
        let (quotient, remainder) = div_rem_unsigned(&self.abs(), &other.abs(), NEWTON_THRESHOLD);
        (
            if self.is_negative() != other.is_negative() {
                -&quotient
            } else {
                quotient
            },
            if self.is_negative() {
                -&remainder
            } else {
                remainder
            },
        )
    }

    /// the greatest common divisor, never negative (`gcd(0, 0)` is 0), by
    /// Euclid's algorithm
    pub fn gcd(&self, other: &Integer) -> Integer {
        let (mut a, mut b) = (self.abs(), other.abs());
        while !b.is_zero() {
            (a, b) = (b.clone(), &a % &b);
        }
        a
    }

    /// its size without the sign byte, 0 for zero
    fn magnitude_size(&self) -> usize {
        trimmed(&self.extended(self.size())).len()
    }
}

/// `a / b` and `a % b`, `a` and `b` not negative, `b` not zero
fn div_rem_unsigned(a: &Integer, b: &Integer, threshold: usize) -> (Integer, Integer) {
    if a < b {
        return (Integer::from(0u8), a.clone());
    }
    let (n, m) = (a.magnitude_size(), b.magnitude_size());
    let k = n - m + 2; // the size of the quotient, and a margin
    if k <= threshold {
        return long_division(a, b);
    }
    // `x` is `256^(m+k) / b` up to a few units, so `q` is the quotient up to
    // a few units, which the loops fix
    let x = reciprocal(b, k, threshold);
    let mut quotient = (a * &x).shr_bytes(m + k);
    let one = Integer::from(1u8);
    let mut remainder = a - &(&quotient * b);
    while remainder.is_negative() {
        quotient = &quotient - &one;
        remainder = &remainder + b;
    }
    while remainder >= *b {
        quotient = &quotient + &one;
        remainder = &remainder - b;
    }
    (quotient, remainder)
}

/// `256^(m+k) / b` rounded down, `m` the size of `b`, up to a few units for
/// a large `k`: it is first computed from the `k/2 + 1` first bytes of `b`,
/// then one Newton step doubles its precision, `x + x (256^(m+k) - b x)
/// / 256^(m+k)`
fn reciprocal(b: &Integer, k: usize, threshold: usize) -> Integer {
    let m = b.magnitude_size();
    if k <= threshold {
        return long_division(&Integer::from(1u8).shl_bytes(m + k), b).0;
    }
    let h = k / 2 + 1;
    let top = if m > h { b.shr_bytes(m - h) } else { b.clone() };
    let x = reciprocal(&top, h, threshold).shl_bytes(k - h);
    let error = &Integer::from(1u8).shl_bytes(m + k) - &(b * &x);
    &x + &(&x * &error).shr_bytes(m + k)
}

/// the division of the limbs of `a` by the ones of `b` (Knuth's algorithm
/// D), as numbers
fn long_division(a: &Integer, b: &Integer) -> (Integer, Integer) {
    let (quotient, remainder) = div_rem_limbs(&a.abs_limbs(), &b.abs_limbs());
    (
        Integer::from_limbs(&quotient),
        Integer::from_limbs(&remainder),
    )
}

/// `a / b` and `a % b`, unsigned little-endian limbs without trailing zero
/// limb, `b` not zero
fn div_rem_limbs(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    if a.len() < b.len() {
        return (Vec::new(), a.to_vec());
    }
    if let [d] = b {
        let mut quotient = a.to_vec();
        let remainder = divide_small(&mut quotient, *d);
        return (trim(&quotient).to_vec(), trim(&[remainder]).to_vec());
    }
    // the divisor is shifted to have its high bit set: the estimate of a
    // limb of the quotient is then at most 2 too large
    let shift = b[b.len() - 1].leading_zeros();
    let b = shifted_left(b, shift, 0);
    let mut a = shifted_left(a, shift, 1);
    let n = b.len();
    let mut quotient = vec![0u64; a.len() - n];
    for j in (0..quotient.len()).rev() {
        let top = (u128::from(a[j + n]) << 64) | u128::from(a[j + n - 1]);
        let (mut estimate, mut rest) = (top / u128::from(b[n - 1]), top % u128::from(b[n - 1]));
        while estimate > u128::from(u64::MAX)
            || estimate * u128::from(b[n - 2]) > (rest << 64 | u128::from(a[j + n - 2]))
        {
            estimate -= 1;
            rest += u128::from(b[n - 1]);
            if rest > u128::from(u64::MAX) {
                break;
            }
        }
        quotient[j] = subtract_multiple(&mut a[j..=j + n], &b, estimate as u64);
    }
    a.truncate(n);
    let remainder = shifted_right(&a, shift);
    (trim(&quotient).to_vec(), trim(&remainder).to_vec())
}

/// `limbs / d` in place, and the remainder
pub(crate) fn divide_small(limbs: &mut [u64], d: u64) -> u64 {
    let mut remainder = 0u128;
    for limb in limbs.iter_mut().rev() {
        let current = (remainder << 64) | u128::from(*limb);
        *limb = (current / u128::from(d)) as u64;
        remainder = current % u128::from(d);
    }
    remainder as u64
}

/// `limbs * 2^shift` (`shift` below 64) in `len(limbs) + extra` limbs
fn shifted_left(limbs: &[u64], shift: u32, extra: usize) -> Vec<u64> {
    let mut out = vec![0; limbs.len() + extra];
    for (i, &limb) in limbs.iter().enumerate() {
        out[i] |= limb << shift;
        if shift > 0 && limb >> (64 - shift) != 0 {
            out[i + 1] |= limb >> (64 - shift);
        }
    }
    out
}

/// `limbs / 2^shift` (`shift` below 64) rounded down
fn shifted_right(limbs: &[u64], shift: u32) -> Vec<u64> {
    (0..limbs.len())
        .map(|i| {
            let high = limbs.get(i + 1).copied().unwrap_or(0);
            (limbs[i] >> shift)
                | high
                    .checked_shl(64 - shift)
                    .filter(|_| shift > 0)
                    .unwrap_or(0)
        })
        .collect()
}

/// `window -= estimate * b` where the window has one more limb than `b`;
/// if it was too large by one, `b` is added back: the digit of the quotient
fn subtract_multiple(window: &mut [u64], b: &[u64], mut estimate: u64) -> u64 {
    let (mut carry, mut borrow) = (0u64, false);
    for (limb, &b) in window.iter_mut().zip(b) {
        let product = u128::from(estimate) * u128::from(b) + u128::from(carry);
        carry = (product >> 64) as u64;
        let (diff, b1) = limb.overflowing_sub(product as u64);
        let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
        (*limb, borrow) = (diff, b1 || b2);
    }
    let top = window.len() - 1;
    let (diff, b1) = window[top].overflowing_sub(carry);
    let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
    window[top] = diff;
    if b1 || b2 {
        estimate -= 1;
        let mut carry = false;
        for (limb, &b) in window.iter_mut().zip(b) {
            let (sum, c1) = limb.overflowing_add(b);
            let (sum, c2) = sum.overflowing_add(u64::from(carry));
            (*limb, carry) = (sum, c1 || c2);
        }
        window[top] = window[top].wrapping_add(u64::from(carry));
    }
    estimate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the Newton iteration, with a threshold low enough to be reached
    #[test]
    fn newton_division() {
        let remainder: Integer = "5".repeat(50).parse().unwrap();
        for (x, y) in [
            ("123456789".repeat(40), "9876543210".repeat(12)),
            ("7".repeat(100), "3".repeat(60)),
            ("9".repeat(500), "987654321".repeat(12)),
            ("9".repeat(3000), "1".repeat(900)),
        ] {
            let (x, y): (Integer, Integer) = (x.parse().unwrap(), y.parse().unwrap());
            let a = &(&x * &y) + &remainder;
            for threshold in [8, 32] {
                let (q, r) = div_rem_unsigned(&a, &y, threshold);
                assert_eq!(
                    (q, r),
                    (x.clone(), remainder.clone()),
                    "threshold {threshold}"
                );
            }
        }
    }
}
