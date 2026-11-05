//! Kernel IR: untyped, names resolved.
//!
//! Built from `sir` by the resolution: a file makes a `Module`; every
//! definition gets an id (`ExprId`, `TypeId`: its module and its index in
//! it), and every use is resolved to it (`Node<Identifier>`, shown `a@0.3`).
//! Still the shape of `sir` for now: the graph of definitions and the
//! environments come next (v0.2.0-beta.3, step 3.4).

pub mod command;
pub mod definition;
pub mod expression;
pub mod module;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::common::Node;
pub use command::Command;
pub use command::CommandKind;
pub use definition::{DefInfo, DefRef, ExprId, Identifier, ModuleId, ModuleInfo, TypeId};
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::ExpressionDefinition;
pub use expression::pattern::Pattern;
pub use module::Module;
pub use ty::Type;
pub use ty::definition::TypeDefinition;
