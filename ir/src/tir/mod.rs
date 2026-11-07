//! Typed IR: typed abstract syntax tree.
//!
//! Built from `kir` by `typing`: same layout as `kir`, a span on every node,
//! every expression has its type, and every use names its definition
//! (`Identifier`, shown `a@0`). Type definitions leave no command: they only
//! give a type to their name.

pub mod command;
pub mod definition;
pub mod expression;
pub mod module;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::kir::{ExprId, ModuleId, Node, TypeId};
pub use command::{Command, CommandKind, Help};
#[allow(deprecated)]
pub use definition::DefId;
pub use definition::{DefInfo, Identifier};
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::ExpressionDefinition;
pub use expression::pattern::Pattern;
pub use module::Module;
pub use ty::Type;
