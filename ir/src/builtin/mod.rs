//! The types known by the compiler: `Type` and its integers (`Signed`,
//! `Unsigned`, `Integer`) and floating-point numbers (`Float`).

mod ty;

pub use ty::{Float, Integer, Signed, Type, Unsigned};
