//! Pieces shared by every IR. The module is private: each IR re-exports what
//! it uses (`pir::ty::BuiltinType`, `kir::Documentation`, …), so a client never
//! writes `common`.

mod builtin;
mod documentation;
mod node;
mod printer;

pub use builtin::BuiltinType;
pub use documentation::Documentation;
pub use node::Node;
pub use printer::{Pretty, Printer, Theme};
