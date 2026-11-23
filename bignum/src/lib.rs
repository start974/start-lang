//! Numbers of any size: `BInt`, signed, in bytes; `BUint`, not negative, in
//! `u64` limbs; `utils`, what they share.

#[macro_use]
mod utils;

mod bint;
mod buint;

pub use bint::{BInt, Limb};
pub use buint::BUint;
pub use utils::error::{ParseIntegerError, TryFromIntegerError};
