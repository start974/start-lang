use std::iter::once;

use crate::Integer;

mod private {
    pub trait Sealed {}
}

/// The primitive integer types, which an `Integer` is read and built from as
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

impl Integer {
    /// an iterator over its limbs of type `T`, from the lowest: the last one
    /// is completed with its sign, `255` is `[255u8, 0]` or `[255u16]`, and
    /// `-1` is `[0xFFu8]` or `[u16::MAX]`
    pub fn limbs<T: Limb>(&self) -> impl Iterator<Item = T> + '_ {
        let (limbs, rest) = T::whole_limbs(&self.bytes);
        // the last limb, completed with the sign
        let mut last = [if self.is_negative() { -1 } else { 0 }; 16];
        last[..rest.len()].copy_from_slice(rest);
        limbs.chain(once(T::from_le_chunk(&last)).filter(|_| !rest.is_empty()))
    }
}

/// the number of the limbs of an iterator, little-endian and in two's
/// complement (`[0xFFFFu16]` is -1: a lone limb has its sign; none is zero)
impl<T: Limb> FromIterator<T> for Integer {
    fn from_iter<I>(limbs: I) -> Integer
    where
        I: IntoIterator<Item = T>,
    {
        let limbs = limbs.into_iter();
        let mut bytes = Vec::with_capacity(limbs.size_hint().0 * T::WIDTH + 1);
        for limb in limbs {
            limb.push_le_bytes(&mut bytes);
        }
        Integer::from(bytes)
    }
}

/// The multiplication, the division and the display work on limbs: the
/// absolute value as little-endian `u64`, which takes eight times fewer steps
/// than the bytes, and `u128` for the intermediate results.
impl Integer {
    /// its absolute value in `u64` limbs, without trailing zero limb (none
    /// for zero)
    pub(crate) fn abs_limbs(&self) -> Vec<u64> {
        let negated;
        let abs = if self.is_negative() {
            negated = -self;
            &negated
        } else {
            self
        };
        let mut limbs: Vec<u64> = abs.limbs().collect();
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        limbs
    }

    /// the non-negative number of these `u64` limbs
    pub(crate) fn from_limbs(limbs: &[u64]) -> Integer {
        limbs.iter().copied().chain([0]).collect() // a zero limb for the sign
    }
}

/// `limbs` without its trailing zero limbs
pub(crate) fn trim(limbs: &[u64]) -> &[u64] {
    &limbs[..limbs.iter().rposition(|&l| l != 0).map_or(0, |i| i + 1)]
}
