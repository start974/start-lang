use std::str::FromStr;

use crate::Integer;

/// why a string is not an integer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseIntegerError {
    /// no digit
    Empty,
    /// a character that is not a digit of the base
    InvalidDigit,
}

impl Integer {
    /// the number written in `digits` in base `radix` (2 to 36), with an
    /// optional `-` first; read as many digits at a time as fit in a `u64`
    pub fn from_str_radix(digits: &str, radix: u32) -> Result<Integer, ParseIntegerError> {
        assert!((2..=36).contains(&radix), "radix out of range");
        let (negative, digits) = match digits.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, digits),
        };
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
        let number = Integer::from_limbs(&limbs);
        Ok(if negative { -&number } else { number })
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

/// `limbs * factor + add` in place, `limbs` little-endian
fn mul_add(limbs: &mut Vec<u64>, factor: u64, add: u64) {
    let mut carry = u128::from(add);
    for limb in limbs.iter_mut() {
        let value = u128::from(*limb) * u128::from(factor) + carry;
        (*limb, carry) = (value as u64, value >> 64);
    }
    if carry > 0 {
        limbs.push(carry as u64);
    }
}

/// a number in base 10
impl FromStr for Integer {
    type Err = ParseIntegerError;

    fn from_str(digits: &str) -> Result<Integer, ParseIntegerError> {
        Integer::from_str_radix(digits, 10)
    }
}
