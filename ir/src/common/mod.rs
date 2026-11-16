//! Pieces shared by every IR. The module is private: each IR re-exports what
//! it uses (`pir::ty::BuiltinType`, `sir::Node`, …), so a client never
//! writes `common`.

mod builtin;
mod node;
mod printer;

pub use builtin::BuiltinType;
pub use node::Node;
pub use printer::{Plain, Pretty, Printer, Theme, item, section};
