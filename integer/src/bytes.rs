use crate::Integer;

impl Integer {
    /// its bytes sign-extended to `n` bytes (`n` is at least its size)
    pub(crate) fn extended(&self, n: usize) -> Vec<u8> {
        let mut bytes: Vec<u8> = self.bytes.iter().map(|&b| b as u8).collect();
        bytes.resize(n, if self.is_negative() { 0xFF } else { 0 });
        bytes
    }
}

/// the number of these two's complement `bytes`
pub(crate) fn from_unsigned(bytes: Vec<u8>) -> Integer {
    Integer::from(bytes.into_iter().map(|b| b as i8).collect::<Vec<_>>())
}

/// `x` without its trailing zero bytes
pub(crate) fn trimmed(x: &[u8]) -> &[u8] {
    &x[..x.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1)]
}

/// the number with these little-endian two's complement `bytes`, in its
/// shortest form (none is zero)
impl From<Vec<i8>> for Integer {
    fn from(mut bytes: Vec<i8>) -> Integer {
        while let [.., before, last] = bytes[..] {
            if !((last == 0 && before >= 0) || (last as u8 == 0xFFu8 && before < 0)) {
                break;
            }
            bytes.pop();
        }
        if bytes.is_empty() {
            bytes.push(0);
        }
        Integer { bytes }
    }
}

/// the number of the little-endian two's complement limbs of an iterator, of
/// each primitive integer type `$t` (`u16`: `[0xFFFF]` is 65535 as a `u16`
/// limb and `-1` as the only limb of the number, whatever its type)
macro_rules! from_limbs {
    ($($t:ident)*) => {$(
        impl FromIterator<$t> for Integer {
            fn from_iter<I>(limbs: I) -> Integer
            where
                I: IntoIterator<Item = $t>,
            {
                let bytes = limbs.into_iter().flat_map(|limb| limb.to_le_bytes());
                Integer::from(bytes.map(|b| b as i8).collect::<Vec<_>>())
            }
        }
    )*};
}

from_limbs!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

/// the limbs of a number, little-endian two's complement, of each primitive
/// integer type `$t`: its bytes extended by the sign to fill the last limb
/// (the inverse of `FromIterator`)
macro_rules! into_limbs {
    ($($t:ident)*) => {$(
        impl From<&Integer> for Vec<$t> {
            fn from(number: &Integer) -> Vec<$t> {
                let width = size_of::<$t>();
                let bytes = number.extended(number.size().next_multiple_of(width));
                bytes
                    .chunks_exact(width)
                    .map(|chunk| <$t>::from_le_bytes(chunk.try_into().expect("a whole limb")))
                    .collect()
            }
        }

        impl From<Integer> for Vec<$t> {
            fn from(number: Integer) -> Vec<$t> {
                Vec::from(&number)
            }
        }
    )*};
}

into_limbs!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);
