#[macro_use]
mod operator;

mod add;
mod bit;
mod bytes;
mod cmp;
mod convert;
mod display;
mod div;
mod limb;
mod mul;
mod parse;
mod pow;
mod shift;

pub use convert::TryFromIntegerError;
pub use limb::Limb;
pub use parse::ParseIntegerError;

/// an integer of any size, in `bytes` little-endian and in two's complement,
/// the shortest that hold it (never a redundant sign byte): the sign is the
/// one of the last byte, so `255` takes two bytes, `255` then `0`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Integer {
    bytes: Vec<i8>,
}

impl Integer {
    /// the number of bytes it uses
    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    /// its bytes, little-endian
    pub fn as_bytes(&self) -> &[i8] {
        &self.bytes
    }

    pub fn is_zero(&self) -> bool {
        self.bytes == [0]
    }

    pub fn is_negative(&self) -> bool {
        self.bytes.last().is_some_and(|&b| b < 0)
    }

    /// its absolute value
    pub fn abs(&self) -> Integer {
        if self.is_negative() {
            -self
        } else {
            self.clone()
        }
    }
}
