//! The commands of `pir`: a module and a type for each one, its keyword and
//! its content; the sandbox lists the ones it holds (`file::sandbox::Command`).

pub mod check;
pub mod definition;
pub mod eval;
pub mod help;
pub mod main;
pub mod ty;

pub use check::Check;
pub use definition::Definition;
pub use eval::Eval;
pub use help::Help;
pub use main::Main;
pub use ty::Type;
