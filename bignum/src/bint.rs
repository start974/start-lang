use std::cmp::Ordering;
use std::fmt;
use std::ops::{Neg, Not};
use std::str::FromStr;

use crate::{BUint, ParseIntegerError, TryFromIntegerError};

// ============================================================================
// Number
// ============================================================================

/// a number of any size: a sign and a `BUint`, its magnitude. Zero is never
/// negative, so that two equal numbers are equal fields. Each operation
/// settles the sign and calls the one of the `BUint`.
///
/// The bit operators, the right shift (which rounds towards `-∞`) and the
/// limbs work as on the two's complement of the number, as for the primitive
/// types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BInt {
    negative: bool,
    magnitude: BUint,
}

impl BInt {
    /// the number of this sign and magnitude (a zero is not negative)
    fn new(negative: bool, magnitude: BUint) -> BInt {
        BInt {
            negative: negative && !magnitude.is_zero(),
            magnitude,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.magnitude.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// its absolute value
    pub fn abs(&self) -> BInt {
        BInt::new(false, self.magnitude.clone())
    }

    /// the number of bytes of its two's complement, the shortest that holds
    /// it (see `to_bytes`)
    pub fn size(&self) -> usize {
        self.to_bytes().len()
    }

    /// its bytes, little-endian and in two's complement, the shortest that
    /// hold it (never a redundant sign byte): the sign is the one of the last
    /// byte, so `255` takes two bytes, `255` then `0`
    pub fn to_bytes(&self) -> Vec<i8> {
        let limbs = self.twos(self.magnitude.as_limbs().len() + 1);
        let mut bytes: Vec<i8> = limbs
            .iter()
            .flat_map(|limb| limb.to_le_bytes())
            .map(|byte| byte as i8)
            .collect();
        while let [.., before, last] = bytes[..] {
            if !((last == 0 && before >= 0) || (last as u8 == 0xFF && before < 0)) {
                break;
            }
            bytes.pop();
        }
        bytes
    }

    /// its two's complement in `n` limbs, little-endian (`n` is above the
    /// size of its magnitude, so that the last bit is the sign)
    fn twos(&self, n: usize) -> Vec<u64> {
        let mut limbs = self.magnitude.as_limbs().to_vec();
        limbs.resize(n, 0);
        if self.negative {
            negate_limbs(&mut limbs);
        }
        limbs
    }

    /// the number with this two's complement in limbs, little-endian: its
    /// sign is the last bit (none is zero)
    fn from_twos(mut limbs: Vec<u64>) -> BInt {
        let negative = limbs.last().is_some_and(|limb| limb >> 63 == 1);
        if negative {
            negate_limbs(&mut limbs);
        }
        BInt::new(negative, BUint::new(limbs))
    }
}

/// `limbs` negated in place, in two's complement: invert, add one
fn negate_limbs(limbs: &mut [u64]) {
    let mut carry = true;
    for limb in limbs {
        let (value, overflow) = (!*limb).overflowing_add(u64::from(carry));
        (*limb, carry) = (value, overflow);
    }
}

// ============================================================================
// Operators
// ============================================================================

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Add add +, AddAssign add_assign, BInt::plus);

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Sub sub -, SubAssign sub_assign, BInt::minus);

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Mul mul *, MulAssign mul_assign, BInt::multiply);

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Div div /, DivAssign div_assign, |a: &BInt, b: &BInt| a.div_rem(b).0);

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Rem rem %, RemAssign rem_assign, |a: &BInt, b: &BInt| a.div_rem(b).1);

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; BitAnd bitand &, BitAndAssign bitand_assign, |a: &BInt, b: &BInt| a.bitwise(b, |x, y| x & y));

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; BitOr bitor |, BitOrAssign bitor_assign, |a: &BInt, b: &BInt| a.bitwise(b, |x, y| x | y));

binary_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; BitXor bitxor ^, BitXorAssign bitxor_assign, |a: &BInt, b: &BInt| a.bitwise(b, |x, y| x ^ y));

shift_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Shl shl <<, ShlAssign shl_assign, BInt::shl_bits);

shift_operator!(BInt, [u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize]; Shr shr >>, ShrAssign shr_assign, BInt::shr_bits);

impl Neg for &BInt {
    type Output = BInt;

    fn neg(self) -> BInt {
        BInt::new(!self.negative, self.magnitude.clone())
    }
}

impl Neg for BInt {
    type Output = BInt;

    fn neg(self) -> BInt {
        -&self
    }
}

impl Not for &BInt {
    type Output = BInt;

    /// `-self - 1`, as in two's complement
    fn not(self) -> BInt {
        &-self - 1u8
    }
}

impl Not for BInt {
    type Output = BInt;

    fn not(self) -> BInt {
        !&self
    }
}

// ============================================================================
// Addition, subtraction, multiplication
// ============================================================================

impl BInt {
    /// `self + other`: the magnitudes added if the signs are the same, else
    /// the smaller taken off the larger, which gives its sign
    pub(crate) fn plus(&self, other: &BInt) -> BInt {
        self.add_signed(&other.magnitude, other.negative)
    }

    /// `self - other`
    pub(crate) fn minus(&self, other: &BInt) -> BInt {
        self.add_signed(&other.magnitude, !other.negative)
    }

    /// `self + (-1)^negative * magnitude`
    fn add_signed(&self, magnitude: &BUint, negative: bool) -> BInt {
        if self.negative == negative {
            return BInt::new(negative, &self.magnitude + magnitude);
        }
        match self.magnitude.cmp(magnitude) {
            Ordering::Less => BInt::new(negative, magnitude - &self.magnitude),
            _ => BInt::new(self.negative, &self.magnitude - magnitude),
        }
    }

    /// `self * other`: the sign is negative if the signs differ
    pub(crate) fn multiply(&self, other: &BInt) -> BInt {
        BInt::new(
            self.negative != other.negative,
            &self.magnitude * &other.magnitude,
        )
    }
}

// ============================================================================
// Division, gcd, power
// ============================================================================

impl BInt {
    /// the quotient and the remainder, rounded towards zero (the remainder
    /// has the sign of `self`, as for the primitive types); panics if
    /// `other` is zero
    pub fn div_rem(&self, other: &BInt) -> (BInt, BInt) {
        let (quotient, remainder) = self.magnitude.div_rem(&other.magnitude);
        (
            BInt::new(self.negative != other.negative, quotient),
            BInt::new(self.negative, remainder),
        )
    }

    /// the greatest common divisor, never negative (`gcd(0, 0)` is 0)
    pub fn gcd(&self, other: &BInt) -> BInt {
        BInt::new(false, self.magnitude.gcd(&other.magnitude))
    }

    /// `self` to the power `exp` (`0^0` is 1); panics if `exp` is negative
    pub fn pow(&self, exp: &BInt) -> BInt {
        assert!(!exp.negative, "negative exponent");
        let odd = exp
            .magnitude
            .as_limbs()
            .first()
            .is_some_and(|limb| limb & 1 == 1);
        BInt::new(self.negative && odd, self.magnitude.pow(&exp.magnitude))
    }
}

// ============================================================================
// Bits and shifts
// ============================================================================

impl BInt {
    /// `op` on each limb of the two numbers in two's complement, the shorter
    /// one extended by its sign: it is the operation on the numbers
    fn bitwise<F>(&self, other: &BInt, op: F) -> BInt
    where
        F: Fn(u64, u64) -> u64,
    {
        let n = self
            .magnitude
            .as_limbs()
            .len()
            .max(other.magnitude.as_limbs().len())
            + 1;
        let limbs = self.twos(n).into_iter().zip(other.twos(n));
        BInt::from_twos(limbs.map(|(a, b)| op(a, b)).collect())
    }

    /// `self * 2^bits`
    fn shl_bits(&self, bits: usize) -> BInt {
        BInt::new(self.negative, self.magnitude.shl_bits(bits))
    }

    /// `self / 2^bits` rounded down (towards `-∞`): for a negative number,
    /// `-(((m - 1) >> bits) + 1)` with `m` its magnitude
    fn shr_bits(&self, bits: usize) -> BInt {
        if !self.negative {
            return BInt::new(false, self.magnitude.shr_bits(bits));
        }
        let shifted = (&self.magnitude - 1u8).shr_bits(bits);
        BInt::new(true, &shifted + 1u8)
    }
}

// ============================================================================
// Comparison
// ============================================================================

impl BInt {
    /// by sign, then by magnitude (reversed if negative)
    fn compare(&self, other: &BInt) -> Ordering {
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.magnitude.cmp(&other.magnitude),
            (true, true) => other.magnitude.cmp(&self.magnitude),
        }
    }
}

impl Ord for BInt {
    fn cmp(&self, other: &BInt) -> Ordering {
        self.compare(other)
    }
}

impl PartialOrd for BInt {
    fn partial_cmp(&self, other: &BInt) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `==` and `<` between a `BInt` and each of the primitive integer types
macro_rules! primitive_comparison {
    ($($t:ident)*) => {$(
        impl PartialEq<$t> for BInt {
            fn eq(&self, other: &$t) -> bool {
                self.compare(&BInt::from(*other)).is_eq()
            }
        }

        impl PartialOrd<$t> for BInt {
            fn partial_cmp(&self, other: &$t) -> Option<Ordering> {
                Some(self.compare(&BInt::from(*other)))
            }
        }
    )*};
}

primitive_comparison!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

// ============================================================================
// Conversions
// ============================================================================

impl From<&BUint> for BInt {
    fn from(number: &BUint) -> BInt {
        BInt::new(false, number.clone())
    }
}

impl From<BUint> for BInt {
    fn from(number: BUint) -> BInt {
        BInt::new(false, number)
    }
}

/// the number is not negative
impl TryFrom<&BInt> for BUint {
    type Error = TryFromIntegerError;

    fn try_from(number: &BInt) -> Result<BUint, TryFromIntegerError> {
        match number.negative {
            true => Err(TryFromIntegerError),
            false => Ok(number.magnitude.clone()),
        }
    }
}

impl TryFrom<BInt> for BUint {
    type Error = TryFromIntegerError;

    fn try_from(number: BInt) -> Result<BUint, TryFromIntegerError> {
        BUint::try_from(&number)
    }
}

macro_rules! from_unsigned {
    ($($t:ident)*) => {$(
        impl From<$t> for BInt {
            fn from(value: $t) -> BInt {
                BInt::new(false, BUint::from(value))
            }
        }

        impl TryFrom<&BInt> for $t {
            type Error = TryFromIntegerError;

            fn try_from(value: &BInt) -> Result<$t, TryFromIntegerError> {
                match value.negative {
                    true => Err(TryFromIntegerError),
                    false => <$t>::try_from(&value.magnitude),
                }
            }
        }
    )*};
}

from_unsigned!(u8 u16 u32 u64 u128 usize);

macro_rules! from_signed {
    ($($t:ident)*) => {$(
        impl From<$t> for BInt {
            fn from(value: $t) -> BInt {
                BInt::new(value < 0, BUint::from(value.unsigned_abs()))
            }
        }

        impl TryFrom<&BInt> for $t {
            type Error = TryFromIntegerError;

            /// the magnitude fits below `MAX`, or `MIN` if it is negative
            fn try_from(value: &BInt) -> Result<$t, TryFromIntegerError> {
                let magnitude = u128::try_from(&value.magnitude)?;
                if value.negative {
                    if magnitude > (<$t>::MIN.unsigned_abs() as u128) {
                        return Err(TryFromIntegerError);
                    }
                    Ok((magnitude as $t).wrapping_neg())
                } else {
                    <$t>::try_from(magnitude).map_err(|_| TryFromIntegerError)
                }
            }
        }
    )*};
}

from_signed!(i8 i16 i32 i64 i128 isize);

/// the number with these bytes, little-endian and in two's complement
/// (none is zero)
impl From<Vec<i8>> for BInt {
    fn from(bytes: Vec<i8>) -> BInt {
        let fill = if bytes.last().is_some_and(|&byte| byte < 0) {
            0xFF
        } else {
            0
        };
        let mut bytes: Vec<u8> = bytes.into_iter().map(|byte| byte as u8).collect();
        bytes.resize(bytes.len().next_multiple_of(8), fill);
        let limbs = bytes
            .chunks_exact(8)
            .map(|chunk| u64::from_le_bytes(chunk.try_into().expect("8 bytes")));
        BInt::from_twos(limbs.collect())
    }
}

// ============================================================================
// Limbs
// ============================================================================

mod private {
    pub trait Sealed {}
}

/// The primitive integer types, which a `BInt` is read and built from as
/// a sequence of limbs: its bytes, little-endian and in two's complement, by
/// groups of `size_of::<Self>()`. Only they implement it.
pub trait Limb: Copy + 'static + private::Sealed {
    /// the number of bytes of a limb
    const WIDTH: usize;

    /// the limb of the first `WIDTH` of `bytes`
    #[doc(hidden)]
    fn from_le_chunk(bytes: &[i8]) -> Self;

    /// the limbs of the whole groups of `WIDTH` bytes of `bytes`, and the
    /// bytes left
    #[doc(hidden)]
    fn whole_limbs(bytes: &[i8]) -> (impl Iterator<Item = Self>, &[i8]);

    /// the bytes of the limb, appended to `bytes`
    #[doc(hidden)]
    fn push_le_bytes(self, bytes: &mut Vec<i8>);
}

macro_rules! limbs {
    ($($t:ident)*) => {$(
        impl private::Sealed for $t {}

        impl Limb for $t {
            const WIDTH: usize = size_of::<$t>();

            fn from_le_chunk(bytes: &[i8]) -> $t {
                let bytes: &[i8; size_of::<$t>()] = bytes[..Self::WIDTH].try_into().expect("a limb");
                $t::from_le_bytes(bytes.map(|b| b as u8))
            }

            fn whole_limbs(bytes: &[i8]) -> (impl Iterator<Item = $t>, &[i8]) {
                let (chunks, rest) = bytes.as_chunks::<{ size_of::<$t>() }>();
                (chunks.iter().map(|chunk| $t::from_le_bytes(chunk.map(|b| b as u8))), rest)
            }

            fn push_le_bytes(self, bytes: &mut Vec<i8>) {
                bytes.extend(self.to_le_bytes().map(|b| b as i8));
            }
        }
    )*};
}

limbs!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

impl BInt {
    /// an iterator over its limbs of type `T`, from the lowest: the last one
    /// is completed with its sign, `255` is `[255u8, 0]` or `[255u16]`, and
    /// `-1` is `[0xFFu8]` or `[u16::MAX]`
    pub fn limbs<T>(&self) -> impl Iterator<Item = T>
    where
        T: Limb,
    {
        let bytes = self.to_bytes();
        let (limbs, rest) = T::whole_limbs(&bytes);
        let mut limbs: Vec<T> = limbs.collect();
        if !rest.is_empty() {
            // the last limb, completed with the sign
            let mut last = [if self.negative { -1 } else { 0 }; 16];
            last[..rest.len()].copy_from_slice(rest);
            limbs.push(T::from_le_chunk(&last));
        }
        limbs.into_iter()
    }
}

/// the number of the limbs of an iterator, little-endian and in two's
/// complement (`[0xFFFFu16]` is -1: a lone limb has its sign; none is zero)
impl<T> FromIterator<T> for BInt
where
    T: Limb,
{
    fn from_iter<I>(limbs: I) -> BInt
    where
        I: IntoIterator<Item = T>,
    {
        let limbs = limbs.into_iter();
        let mut bytes = Vec::with_capacity(limbs.size_hint().0 * T::WIDTH + 1);
        for limb in limbs {
            limb.push_le_bytes(&mut bytes);
        }
        BInt::from(bytes)
    }
}

// ============================================================================
// Parse and display
// ============================================================================

impl BInt {
    /// the number written in `digits` in base `radix` (2 to 36), with an
    /// optional `-` first
    pub fn from_str_radix(digits: &str, radix: u32) -> Result<BInt, ParseIntegerError> {
        let (negative, digits) = match digits.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, digits),
        };
        Ok(BInt::new(negative, BUint::from_str_radix(digits, radix)?))
    }
}

/// a number in base 10
impl FromStr for BInt {
    type Err = ParseIntegerError;

    fn from_str(digits: &str) -> Result<BInt, ParseIntegerError> {
        BInt::from_str_radix(digits, 10)
    }
}

impl fmt::Display for BInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.negative, "", &self.magnitude.decimal())
    }
}
