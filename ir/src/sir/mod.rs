//! Surface IR: untyped abstract syntax tree.
//!
//! Built from `pir` by the lowering: `pir` without its artefacts (keyword
//! variants, parentheses, comments, trivia), a span on every node, the
//! documentation as markdown (`documentation`), the commands in source order.
//! No name is resolved: a use is its name and its span (`resolution` builds
//! `kir` from it).
//!
//! Every field is public: the nodes are built directly, as the construction
//! API of `sir`, for code built without a source; unstable until v1.0.

pub mod definition;
pub mod expression;
pub mod file;
mod node;
pub mod printer;
mod query;
pub mod ty;

pub use crate::documentation::{Block, Documentation, Inline};
pub use definition::Definition;
pub use expression::Expression;
pub use expression::literal::{Decimal, Literal, Number, Numeral};
pub use expression::pattern::Pattern;
pub use file::sandbox::Command;
pub use file::{Code, Content, File, Sandbox};
pub use node::Node;
pub use query::Query;
pub use ty::Type;
