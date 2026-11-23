/// the integer does not fit in the primitive type asked
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryFromIntegerError;

/// why a string is not an integer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseIntegerError {
    /// no digit
    Empty,
    /// a character that is not a digit of the base
    InvalidDigit,
}
