use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use crate::utils::limbs::{
    bitwise_limbs, div_rem_limbs, divide_small, karatsuba, mul_add, shifted_left, shifted_right,
    sub_from, sum,
};
use crate::{ParseIntegerError, TryFromIntegerError};

// ============================================================================
// Number
// ============================================================================

/// a number not negative, of any size: its `u64` limbs, little-endian,
/// without trailing zero limb (none for zero), so that two equal numbers
/// have the same limbs. A `BInt` is a sign and a `BUint`.
///
/// There is no `Neg` and no `Not` (the complement of an unbounded number is
/// infinite), a subtraction below zero panics (see `checked_sub`), and the
/// primitive operands of the operators are the unsigned types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BUint {
    limbs: Vec<u64>,
}

impl BUint {
    /// the number of these limbs, whatever their trailing zeros
    pub(crate) fn new(mut limbs: Vec<u64>) -> BUint {
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        BUint { limbs }
    }

    /// its limbs, little-endian, without trailing zero limb
    pub fn as_limbs(&self) -> &[u64] {
        &self.limbs
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    /// the number of bytes of its value, the fewest that hold it (0 for zero)
    pub fn size(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(last) => (self.limbs.len() * 64 - last.leading_zeros() as usize).div_ceil(8),
        }
    }

    /// its value, none above `u128::MAX`
    fn to_u128(&self) -> Option<u128> {
        match self.limbs[..] {
            [] => Some(0),
            [low] => Some(low.into()),
            [low, high] => Some(u128::from(low) | u128::from(high) << 64),
            _ => None,
        }
    }
}

// ============================================================================
// Operators
// ============================================================================

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; Add add +, AddAssign add_assign, BUint::plus);

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; Sub sub -, SubAssign sub_assign, BUint::minus);

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; Mul mul *, MulAssign mul_assign, BUint::multiply);

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; Div div /, DivAssign div_assign, |a: &BUint, b: &BUint| a.div_rem(b).0);

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; Rem rem %, RemAssign rem_assign, |a: &BUint, b: &BUint| a.div_rem(b).1);

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; BitAnd bitand &, BitAndAssign bitand_assign, |a: &BUint, b: &BUint| a.bitwise(b, |x, y| x & y));

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; BitOr bitor |, BitOrAssign bitor_assign, |a: &BUint, b: &BUint| a.bitwise(b, |x, y| x | y));

binary_operator!(BUint, [u8 u16 u32 u64 u128 usize]; BitXor bitxor ^, BitXorAssign bitxor_assign, |a: &BUint, b: &BUint| a.bitwise(b, |x, y| x ^ y));

shift_operator!(BUint, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Shl shl <<, ShlAssign shl_assign, BUint::shl_bits);

shift_operator!(BUint, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Shr shr >>, ShrAssign shr_assign, BUint::shr_bits);

// ============================================================================
// Addition, subtraction, multiplication
// ============================================================================

impl BUint {
    /// `self + other`
    pub(crate) fn plus(&self, other: &BUint) -> BUint {
        BUint::new(sum(&self.limbs, &other.limbs))
    }

    /// `self - other`, none if `other` is larger
    pub fn checked_sub(&self, other: &BUint) -> Option<BUint> {
        if self < other {
            return None;
        }
        let mut limbs = self.limbs.clone();
        sub_from(&mut limbs, &other.limbs);
        Some(BUint::new(limbs))
    }

    /// `self - other`; panics if `other` is larger
    pub(crate) fn minus(&self, other: &BUint) -> BUint {
        self.checked_sub(other)
            .expect("attempt to subtract with overflow")
    }

    /// `self * other` (Karatsuba)
    pub(crate) fn multiply(&self, other: &BUint) -> BUint {
        BUint::new(karatsuba(&self.limbs, &other.limbs))
    }
}

// ============================================================================
// Division, gcd, power
// ============================================================================

/// below this size (in limbs) of the quotient, the long division is faster
/// than the Newton iteration (measured: Newton wins from about 100 kB, that
/// is 12 500 limbs)
const NEWTON_THRESHOLD: usize = 12_500;

impl BUint {
    /// the quotient and the remainder; panics if `other` is zero
    pub fn div_rem(&self, other: &BUint) -> (BUint, BUint) {
        assert!(!other.is_zero(), "division by zero");
        self.div_rem_with(other, NEWTON_THRESHOLD)
    }

    /// `div_rem`, by Newton's iteration if the quotient has more than
    /// `threshold` limbs, else by the long division (Knuth's algorithm D)
    fn div_rem_with(&self, other: &BUint, threshold: usize) -> (BUint, BUint) {
        if self < other {
            return (BUint::new(Vec::new()), self.clone());
        }
        let (n, m) = (self.limbs.len(), other.limbs.len());
        let k = n - m + 2; // the size of the quotient, and a margin
        if k <= threshold {
            let (quotient, remainder) = div_rem_limbs(&self.limbs, &other.limbs);
            return (BUint::new(quotient), BUint::new(remainder));
        }
        // `x` is `B^(m+k) / other` up to a few units (`B` is `2^64`), so
        // `quotient` is the quotient up to a few units, which the loops fix
        let x = other.reciprocal(k, threshold);
        let mut quotient = (self * &x).shr_limbs(m + k);
        let mut product = &quotient * other;
        while product > *self {
            quotient = &quotient - 1u8;
            product = &product - other;
        }
        let mut remainder = self - &product;
        while remainder >= *other {
            quotient = &quotient + 1u8;
            remainder = &remainder - other;
        }
        (quotient, remainder)
    }

    /// `B^(m+k) / self` rounded down, `m` the size of `self`, up to a few
    /// units for a large `k`: it is first computed from the `k/2 + 1` first
    /// limbs of `self`, then one Newton step doubles its precision, `x + x
    /// (B^(m+k) - self x) / B^(m+k)`
    fn reciprocal(&self, k: usize, threshold: usize) -> BUint {
        let m = self.limbs.len();
        let power = BUint::from(1u8).shl_limbs(m + k);
        if k <= threshold {
            return BUint::new(div_rem_limbs(&power.limbs, &self.limbs).0);
        }
        let h = k / 2 + 1;
        let top = if m > h {
            self.shr_limbs(m - h)
        } else {
            self.clone()
        };
        let x = top.reciprocal(h, threshold).shl_limbs(k - h);
        let product = self * &x;
        // the error is not negative if `x` is too small, else it is taken off
        match power.checked_sub(&product) {
            Some(error) => &x + &(&x * &error).shr_limbs(m + k),
            None => {
                let error = &product - &power;
                x.checked_sub(&(&x * &error).shr_limbs(m + k))
                    .unwrap_or_else(|| BUint::new(Vec::new()))
            }
        }
    }

    /// the greatest common divisor (`gcd(0, 0)` is 0), by Euclid's algorithm
    pub fn gcd(&self, other: &BUint) -> BUint {
        let (mut a, mut b) = (self.clone(), other.clone());
        while !b.is_zero() {
            (a, b) = (b.clone(), &a % &b);
        }
        a
    }

    /// `self` to the power `exp` (`0^0` is 1), by squaring: the bits of
    /// `exp` are read from the highest, the result is squared for each and
    /// multiplied by `self` for each bit set
    pub fn pow(&self, exp: &BUint) -> BUint {
        let bits = exp
            .limbs
            .iter()
            .rev()
            .flat_map(|&limb| (0..64).rev().map(move |i| (limb >> i) & 1 == 1));
        let mut result = BUint::from(1u8);
        for bit in bits {
            result = &result * &result;
            if bit {
                result = &result * self;
            }
        }
        result
    }
}

// ============================================================================
// Bits and shifts
// ============================================================================

impl BUint {
    /// `op` on each limb of the two numbers, the shorter one extended by
    /// zeros
    pub(crate) fn bitwise<F>(&self, other: &BUint, op: F) -> BUint
    where
        F: Fn(u64, u64) -> u64,
    {
        BUint::new(bitwise_limbs(&self.limbs, &other.limbs, op))
    }

    /// `self * 2^bits`
    pub(crate) fn shl_bits(&self, bits: usize) -> BUint {
        let mut limbs = vec![0; bits / 64];
        limbs.extend(shifted_left(&self.limbs, (bits % 64) as u32, 1));
        BUint::new(limbs)
    }

    /// `self / 2^bits` rounded down
    pub(crate) fn shr_bits(&self, bits: usize) -> BUint {
        let rest = self.limbs.get(bits / 64..).unwrap_or_default();
        BUint::new(shifted_right(rest, (bits % 64) as u32))
    }

    /// `self * B^n`
    fn shl_limbs(&self, n: usize) -> BUint {
        let mut limbs = vec![0; n];
        limbs.extend(&self.limbs);
        BUint::new(limbs)
    }

    /// `self / B^n` rounded down
    fn shr_limbs(&self, n: usize) -> BUint {
        BUint::new(self.limbs.get(n..).unwrap_or_default().to_vec())
    }
}

// ============================================================================
// Comparison
// ============================================================================

impl Ord for BUint {
    /// the longer is the larger, then the limbs from the last
    fn cmp(&self, other: &BUint) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
}

impl PartialOrd for BUint {
    fn partial_cmp(&self, other: &BUint) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `==` and `<` between a `BUint` and each of the primitive integer types
/// (a negative one is below every `BUint`)
macro_rules! primitive_comparison {
    ($($t:ident)*) => {$(
        impl PartialEq<$t> for BUint {
            fn eq(&self, other: &$t) -> bool {
                self.partial_cmp(other).is_some_and(Ordering::is_eq)
            }
        }

        impl PartialOrd<$t> for BUint {
            fn partial_cmp(&self, other: &$t) -> Option<Ordering> {
                Some(match BUint::try_from(*other) {
                    Ok(other) => self.cmp(&other),
                    Err(_) => Ordering::Greater,
                })
            }
        }
    )*};
}

primitive_comparison!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

// ============================================================================
// Conversions
// ============================================================================

macro_rules! from_unsigned {
    ($($t:ident)*) => {$(
        impl From<$t> for BUint {
            fn from(value: $t) -> BUint {
                BUint::from(u128::from(value as u64))
            }
        }
    )*};
}

from_unsigned!(u8 u16 u32 u64 usize);

impl From<u128> for BUint {
    fn from(value: u128) -> BUint {
        BUint::new(vec![value as u64, (value >> 64) as u64])
    }
}

macro_rules! try_from_signed {
    ($($t:ident)*) => {$(
        impl TryFrom<$t> for BUint {
            type Error = TryFromIntegerError;

            fn try_from(value: $t) -> Result<BUint, TryFromIntegerError> {
                u128::try_from(value)
                    .map(BUint::from)
                    .map_err(|_| TryFromIntegerError)
            }
        }
    )*};
}

try_from_signed!(i8 i16 i32 i64 i128 isize);

macro_rules! try_into_primitive {
    ($($t:ident)*) => {$(
        impl TryFrom<&BUint> for $t {
            type Error = TryFromIntegerError;

            fn try_from(value: &BUint) -> Result<$t, TryFromIntegerError> {
                let value = value.to_u128().ok_or(TryFromIntegerError)?;
                <$t>::try_from(value).map_err(|_| TryFromIntegerError)
            }
        }
    )*};
}

try_into_primitive!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

// ============================================================================
// Parse and display
// ============================================================================

impl BUint {
    /// the number written in `digits` in base `radix` (2 to 36), read as
    /// many digits at a time as fit in a `u64`; a `-` is an invalid digit
    pub fn from_str_radix(digits: &str, radix: u32) -> Result<BUint, ParseIntegerError> {
        assert!((2..=36).contains(&radix), "radix out of range");
        if digits.is_empty() {
            return Err(ParseIntegerError::Empty);
        }
        let (size, mut chars, mut limbs) = (chunk_size(radix), digits.chars().peekable(), vec![]);
        while chars.peek().is_some() {
            let (mut value, mut factor) = (0u64, 1u64);
            for c in chars.by_ref().take(size) {
                let digit = c.to_digit(radix).ok_or(ParseIntegerError::InvalidDigit)?;
                (value, factor) = (
                    value * u64::from(radix) + u64::from(digit),
                    factor * u64::from(radix),
                );
            }
            mul_add(&mut limbs, factor, value);
        }
        Ok(BUint::new(limbs))
    }
}

/// the number of digits in base `radix` that always fit in a `u64`: 19 for
/// base 10
fn chunk_size(radix: u32) -> usize {
    let (radix, mut power, mut size) = (u64::from(radix), u64::from(radix), 1);
    while let Some(next) = power.checked_mul(radix) {
        (power, size) = (next, size + 1);
    }
    size
}

/// a number in base 10
impl FromStr for BUint {
    type Err = ParseIntegerError;

    fn from_str(digits: &str) -> Result<BUint, ParseIntegerError> {
        BUint::from_str_radix(digits, 10)
    }
}

/// 10^19, the largest power of ten in a `u64`
const CHUNK: u64 = 10_000_000_000_000_000_000;

/// the number of digits of `CHUNK`, minus one
const CHUNK_DIGITS: usize = 19;

/// below this size (in limbs) a number is written by dividing its limbs by
/// 10^19, which takes a pass over them for each 19 digits: quadratic, but
/// faster than the recursion on small numbers
const SPLIT_THRESHOLD: usize = 32;

impl BUint {
    /// its digits in base 10: split in two by the power of ten
    /// `10^(19·2^k)` of half its length, each half again, down to numbers
    /// small enough to be written directly. The powers are squared from
    /// `10^19`, so each division is between numbers of similar sizes.
    pub(crate) fn decimal(&self) -> String {
        if self.limbs.len() <= SPLIT_THRESHOLD {
            return self.small_decimal();
        }
        let mut powers = vec![BUint::from(CHUNK)];
        while powers.last().is_some_and(|power| power <= self) {
            let power = powers.last().expect("one power");
            powers.push(power * power);
        }
        let mut digits = String::new();
        self.write_digits(powers.len() - 1, &powers, false, &mut digits);
        digits
    }

    /// `self`, below `powers[level]` (`10^(19·2^level)`), written in `out`:
    /// padded with zeros to its `19·2^level` digits if `pad`, as a part that
    /// is not the first
    fn write_digits(&self, level: usize, powers: &[BUint], pad: bool, out: &mut String) {
        if level == 0 || self.limbs.len() <= SPLIT_THRESHOLD {
            let digits = self.small_decimal();
            if pad {
                let width = CHUNK_DIGITS << level;
                out.extend(std::iter::repeat_n('0', width.saturating_sub(digits.len())));
            }
            out.push_str(&digits);
            return;
        }
        let (high, low) = self.div_rem(&powers[level - 1]);
        // a zero high part is nothing at the start, zeros inside
        let low_pad = pad || !high.is_zero();
        if low_pad {
            high.write_digits(level - 1, powers, pad, out);
        }
        low.write_digits(level - 1, powers, low_pad, out);
    }

    /// its digits in base 10, 19 at a time, by dividing its limbs by 10^19
    fn small_decimal(&self) -> String {
        let mut limbs = self.limbs.clone();
        let mut chunks = Vec::new();
        while !limbs.is_empty() {
            chunks.push(divide_small(&mut limbs, CHUNK));
            while limbs.last() == Some(&0) {
                limbs.pop();
            }
        }
        let mut chunks = chunks.into_iter().rev();
        let mut digits = chunks.next().unwrap_or(0).to_string();
        for c in chunks {
            digits.push_str(&format!("{c:019}"));
        }
        digits
    }
}

impl fmt::Display for BUint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(true, "", &self.decimal())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the Newton iteration, with a threshold low enough to be reached
    #[test]
    fn newton_division() {
        let remainder: BUint = "5".repeat(50).parse().unwrap();
        for (x, y) in [
            ("123456789".repeat(40), "9876543210".repeat(12)),
            ("7".repeat(100), "3".repeat(60)),
            ("9".repeat(500), "987654321".repeat(12)),
            ("9".repeat(3000), "1".repeat(900)),
        ] {
            let (x, y): (BUint, BUint) = (x.parse().unwrap(), y.parse().unwrap());
            let a = &(&x * &y) + &remainder;
            for threshold in [2, 4] {
                let (q, r) = a.div_rem_with(&y, threshold);
                assert_eq!(
                    (q, r),
                    (x.clone(), remainder.clone()),
                    "threshold {threshold}"
                );
            }
        }
    }
}
