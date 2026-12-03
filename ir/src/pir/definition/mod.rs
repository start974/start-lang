//! The definitions of `pir`: one module for each kind; `command` makes them
//! commands.

pub mod expression;
pub mod main;
pub mod ty;

pub use expression::{EqDef, Expression, TypedBy};
pub use main::Main;
pub use ty::Type;
