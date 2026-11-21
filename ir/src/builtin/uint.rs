use std::str::FromStr;

// ============================================================================
// Unsigned integer
// ============================================================================

/// an unsigned integer with its type, the size of its variant: `From` and
/// `from_str_radix` store it in the smallest type that holds it (`U8` up to
/// 255, `U16` up to 65535, and so on up to `u128::MAX`, never `Usize`),
/// `upcast` gives it another type; two equal values of different types are
/// not equal
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UInt {
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),
}

impl UInt {
    /// the number written in `digits` in base `radix` (2 to 36), read digit
    /// by digit: it starts as a `U8` and goes to the next type each time a
    /// digit does not fit, so it ends in the smallest type that holds it
    pub fn from_str_radix(digits: &str, radix: u32) -> Result<UInt, ParseUIntError> {
        if digits.is_empty() {
            return Err(ParseUIntError::Empty);
        }
        let mut number = UInt::U8(0);
        for c in digits.chars() {
            let digit = c.to_digit(radix).ok_or(ParseUIntError::InvalidDigit)?;
            number = loop {
                match number.times_plus(radix, digit) {
                    Some(next) => break next,
                    None => number = number.widen().ok_or(ParseUIntError::TooLarge)?,
                }
            };
        }
        Ok(number)
    }

    /// `self * radix + digit` in its own type, none if it does not fit
    /// (`radix` and `digit` are below 36, so they fit in a `u8`)
    fn times_plus(&self, radix: u32, digit: u32) -> Option<UInt> {
        Some(match self {
            UInt::U8(v) => UInt::U8(v.checked_mul(radix as u8)?.checked_add(digit as u8)?),
            UInt::U16(v) => UInt::U16(v.checked_mul(radix as u16)?.checked_add(digit as u16)?),
            UInt::U32(v) => UInt::U32(v.checked_mul(radix)?.checked_add(digit)?),
            UInt::U64(v) => UInt::U64(v.checked_mul(radix.into())?.checked_add(digit.into())?),
            UInt::U128(v) => UInt::U128(Box::new(
                v.checked_mul(radix.into())?.checked_add(digit.into())?,
            )),
            UInt::Usize(v) => {
                UInt::Usize(v.checked_mul(radix as usize)?.checked_add(digit as usize)?)
            }
        })
    }

    /// the same value in the next type, none for a `U128` (a `Usize` is not
    /// read: a number is read in the smallest type)
    fn widen(self) -> Option<UInt> {
        match self {
            UInt::U8(v) => Some(UInt::U16(v.into())),
            UInt::U16(v) => Some(UInt::U32(v.into())),
            UInt::U32(v) => Some(UInt::U64(v.into())),
            UInt::U64(v) => Some(UInt::U128(Box::new(v.into()))),
            UInt::U128(_) | UInt::Usize(_) => None,
        }
    }

    /// the type it is stored in
    pub fn ty(&self) -> Unsigned {
        match self {
            UInt::U8(_) => Unsigned::U8,
            UInt::U16(_) => Unsigned::U16,
            UInt::U32(_) => Unsigned::U32,
            UInt::U64(_) => Unsigned::U64,
            UInt::U128(_) => Unsigned::U128,
            UInt::Usize(_) => Unsigned::Usize,
        }
    }

    /// its value
    pub fn get(&self) -> u128 {
        match self {
            UInt::U8(v) => (*v).into(),
            UInt::U16(v) => (*v).into(),
            UInt::U32(v) => (*v).into(),
            UInt::U64(v) => (*v).into(),
            UInt::U128(v) => **v,
            UInt::Usize(v) => *v as u128,
        }
    }

    /// the same value in the type `ty` (larger, or smaller if it fits); none if
    /// it does not fit
    pub fn upcast(&self, ty: Unsigned) -> Option<UInt> {
        let v = self.get();
        match ty {
            Unsigned::U8 => u8::try_from(v).ok().map(UInt::U8),
            Unsigned::U16 => u16::try_from(v).ok().map(UInt::U16),
            Unsigned::U32 => u32::try_from(v).ok().map(UInt::U32),
            Unsigned::U64 => u64::try_from(v).ok().map(UInt::U64),
            Unsigned::U128 => Some(UInt::U128(Box::new(v))),
            Unsigned::Usize => usize::try_from(v).ok().map(UInt::Usize),
        }
    }
}

/// why a string is not an unsigned integer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseUIntError {
    /// no digit
    Empty,
    /// a character that is not a digit of the base
    InvalidDigit,
    /// above `u128::MAX`
    TooLarge,
}

/// a number in base 10
impl FromStr for UInt {
    type Err = ParseUIntError;

    fn from_str(digits: &str) -> Result<UInt, ParseUIntError> {
        UInt::from_str_radix(digits, 10)
    }
}

impl std::fmt::Display for UInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get())
    }
}

// Each `From` goes through the one below it, so the number ends in the
// smallest type that holds it, whatever the type it comes from.

impl From<u8> for UInt {
    fn from(value: u8) -> UInt {
        UInt::U8(value)
    }
}

impl From<u16> for UInt {
    fn from(value: u16) -> UInt {
        u8::try_from(value).map_or(UInt::U16(value), UInt::from)
    }
}

impl From<u32> for UInt {
    fn from(value: u32) -> UInt {
        u16::try_from(value).map_or(UInt::U32(value), UInt::from)
    }
}

impl From<u64> for UInt {
    fn from(value: u64) -> UInt {
        u32::try_from(value).map_or(UInt::U64(value), UInt::from)
    }
}

impl From<u128> for UInt {
    fn from(value: u128) -> UInt {
        u64::try_from(value).map_or(UInt::U128(Box::new(value)), UInt::from)
    }
}

// ============================================================================
// Unsigned
// ============================================================================

/// an unsigned integer type, a keyword: `u8` … `usize`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unsigned {
    /// unsigned integer of 8 bits
    U8,
    /// unsigned integer of 16 bits
    U16,
    /// unsigned integer of 32 bits
    U32,
    /// unsigned integer of 64 bits
    U64,
    /// unsigned integer of 128 bits
    U128,
    /// unsigned integer of the size of a pointer
    Usize,
}

impl Unsigned {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Unsigned::U8 => "u8",
            Unsigned::U16 => "u16",
            Unsigned::U32 => "u32",
            Unsigned::U64 => "u64",
            Unsigned::U128 => "u128",
            Unsigned::Usize => "usize",
        }
    }

    /// the largest value of the type (for `usize`, the one of the host)
    pub fn max(self) -> u128 {
        match self {
            Unsigned::U8 => u8::MAX.into(),
            Unsigned::U16 => u16::MAX.into(),
            Unsigned::U32 => u32::MAX.into(),
            Unsigned::U64 => u64::MAX.into(),
            Unsigned::U128 => u128::MAX,
            Unsigned::Usize => usize::MAX as u128,
        }
    }
}
