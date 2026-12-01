//! Surface IR: untyped abstract syntax tree.
//!
//! Built from `pir` by the lowering: `pir` without its artefacts (keyword
//! variants, parentheses, comments, trivia), a span on every node, the
//! documentation as markdown (`documentation`), the commands in source order. No name is resolved:
//! a use is its name and its span (`resolution` builds `kir` from it).
//!
//! Every field is public: the nodes are built directly, as the construction
//! API of `sir`, for code built without a source; unstable until v1.0.

pub mod command;
pub mod documentation;
pub mod expression;
pub mod file;
mod node;
pub mod printer;
pub mod ty;

pub use command::{Command, Definition};
pub use documentation::{Block, Documentation, Inline};
pub use expression::Expression;
pub use expression::constant::{Constant, Decimal, Literal, Number};
pub use expression::definition::ExpressionDefinition;
pub use expression::pattern::Pattern;
pub use file::{Content, File};
pub use node::Node;
pub use ty::Type;
pub use ty::definition::TypeDefinition;
