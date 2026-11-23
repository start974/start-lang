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
    /// optional `-` first
    pub fn from_str_radix(digits: &str, radix: u32) -> Result<Integer, ParseIntegerError> {
        let (negative, digits) = match digits.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, digits),
        };
        if digits.is_empty() {
            return Err(ParseIntegerError::Empty);
        }
        let factor = Integer::from(radix);
        let mut number = Integer::from(0u8);
        for c in digits.chars() {
            let digit = c.to_digit(radix).ok_or(ParseIntegerError::InvalidDigit)?;
            number = &(&number * &factor) + &Integer::from(digit);
        }
        Ok(if negative { -&number } else { number })
    }
}

/// a number in base 10
impl FromStr for Integer {
    type Err = ParseIntegerError;

    fn from_str(digits: &str) -> Result<Integer, ParseIntegerError> {
        Integer::from_str_radix(digits, 10)
    }
}
