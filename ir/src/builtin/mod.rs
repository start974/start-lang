//! The types known by the compiler: `BuiltinType`, its unsigned integers
//! (`Unsigned`) and the way a number is stored (`UInt`).

mod ty;
mod uint;
mod unsigned;

pub use ty::BuiltinType;
pub use uint::{ParseUIntError, UInt};
pub use unsigned::Unsigned;
