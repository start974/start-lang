//! Kernel IR: untyped, names resolved.
//!
//! Built from `sir` by the resolution: every definition gets a `DefId`, and
//! every use is resolved to it (`Node<Identifier>`, shown `a@3`). Still the
//! shape of `sir` for now: the ids as paths, the graph of definitions and the
//! environments come next (v0.2.0-beta.3, step 3).

pub mod command;
pub mod definition;
pub mod expression;
pub mod file;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::common::Node;
pub use command::Command;
pub use command::CommandKind;
pub use definition::{DefId, DefInfo, DefKind, FileId, Identifier};
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::ExpressionDefinition;
pub use expression::pattern::Pattern;
pub use file::File;
pub use ty::Type;
pub use ty::definition::TypeDefinition;
