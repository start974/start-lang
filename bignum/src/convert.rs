use crate::Integer;

/// the integer does not fit in the primitive type asked
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryFromIntegerError;

macro_rules! conversions {
    ($sign:expr; $($t:ty),*) => {$(
        impl From<$t> for Integer {
            fn from(value: $t) -> Integer {
                let mut bytes: Vec<i8> = value.to_le_bytes().map(|b| b as i8).into();
                // an unsigned number needs a sign byte
                bytes.extend($sign);
                Integer::from(bytes)
            }
        }

        impl TryFrom<&Integer> for $t {
            type Error = TryFromIntegerError;

            fn try_from(value: &Integer) -> Result<$t, TryFromIntegerError> {
                value
                    .fit(<$t>::MIN != 0)
                    .map(<$t>::from_le_bytes)
                    .ok_or(TryFromIntegerError)
            }
        }
    )*};
}

conversions!(Some(0); u8, u16, u32, u64, u128, usize);
conversions!(None::<i8>; i8, i16, i32, i64, i128, isize);

impl Integer {
    /// its `N` bytes in a type of `N` bytes, signed or not; none if it does
    /// not fit
    fn fit<const N: usize>(&self, signed: bool) -> Option<[u8; N]> {
        let negative = self.is_negative();
        if negative && !signed {
            return None;
        }
        let fill = if negative { -1 } else { 0 };
        let mut out = [fill; N];
        let n = self.bytes.len().min(N);
        out[..n].copy_from_slice(&self.bytes[..n]);
        let high_ok = self.bytes[n..].iter().all(|&b| b == fill);
        let sign_ok = !signed || (out[N - 1] < 0) == negative;
        (high_ok && sign_ok).then(|| out.map(|b| b as u8))
    }
}
