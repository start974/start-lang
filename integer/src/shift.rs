use crate::Integer;
use crate::bytes::from_unsigned;

impl Integer {
    /// `self * 256^n`
    pub(crate) fn shl_bytes(&self, n: usize) -> Integer {
        let mut bytes = vec![0; n];
        bytes.extend(&self.bytes);
        Integer::from(bytes)
    }

    /// `self / 256^n` rounded down
    pub(crate) fn shr_bytes(&self, n: usize) -> Integer {
        match self.bytes.get(n..) {
            Some(rest) if !rest.is_empty() => Integer::from(rest.to_vec()),
            _ => Integer::from(if self.is_negative() { -1i8 } else { 0 }),
        }
    }

    /// `self * 2^bits`
    pub(crate) fn shl_bits(&self, bits: usize) -> Integer {
        self.shl_bytes(bits / 8) * &Integer::from(1u16 << (bits % 8))
    }

    /// `self / 2^bits` rounded down: each byte takes the low bits of the
    /// next one (the sign for the last) on its left
    pub(crate) fn shr_bits(&self, bits: usize) -> Integer {
        let shifted = self.shr_bytes(bits / 8);
        let bits = (bits % 8) as u32;
        let bytes = shifted.extended(shifted.size());
        let sign = if shifted.is_negative() { 0xFF } else { 0 };
        let next = bytes.iter().skip(1).chain([&sign]);
        let shifted = bytes
            .iter()
            .zip(next)
            .map(|(&b, &next)| (b >> bits) | next.checked_shl(8 - bits).unwrap_or(0));
        from_unsigned(shifted.collect())
    }
}

shift_operator!(Shl shl <<, ShlAssign shl_assign, Integer::shl_bits);

shift_operator!(Shr shr >>, ShrAssign shr_assign, Integer::shr_bits);

/// a number of bits, as a `usize`; panics if it is negative or too large
pub(crate) fn amount<T: TryInto<usize>>(bits: T) -> usize {
    let Ok(bits) = bits.try_into() else {
        panic!("invalid shift amount");
    };
    bits
}
