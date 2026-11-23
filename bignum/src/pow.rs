use crate::Integer;

impl Integer {
    /// `self` to the power `exp` (`0^0` is 1), by squaring: the bits of
    /// `exp` are read from the highest, the result is squared for each and
    /// multiplied by `self` for each bit set; panics if `exp` is negative
    pub fn pow(&self, exp: &Integer) -> Integer {
        assert!(!exp.is_negative(), "negative exponent");
        let bits = exp
            .as_bytes()
            .iter()
            .rev()
            .flat_map(|&b| (0..8).rev().map(move |i| (b as u8 >> i) & 1 == 1));
        let mut result = Integer::from(1u8);
        for bit in bits {
            result = &result * &result;
            if bit {
                result = &result * self;
            }
        }
        result
    }
}
