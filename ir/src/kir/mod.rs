//! Kernel IR: untyped, names resolved.
//!
//! Built from `sir` by the resolution: a file makes a `Module`, its
//! definitions (each one at the index of its id: `ExprId`, `TypeId`, its
//! module and its index in it) and its commands in order. A use is the id of
//! its definition alone (`Node<ExprId>`); its name is in the module that
//! defines it, so a module is printed with the names (`DocBuilder::with_aux`, shown
//! `a@0.3`).

pub mod command;
pub mod dependencies;
mod documented;
pub mod expression;
pub mod module;
pub mod name;
mod named;
mod scope;
mod state;
pub mod ty;

pub use crate::documentation::Documentation;
pub use crate::sir::Node;
pub use command::{Command, CommandKind};
pub use dependencies::Dependencies;
pub(crate) use documented::doc_of;
pub use documented::{Documented, DocumentedStore};
pub use expression::Expression;
pub use expression::definition::{ExprDef, ExprId, ExprStore};
pub use expression::literal::Literal;
pub use module::{Module, ModuleId};
pub use name::{Name, NameKind};
pub use named::{Named, NamedStore, Names, reference};
pub use scope::{DefId, Scope};
use state::State;
pub use ty::Type;
pub use ty::definition::TypeStore;
pub use ty::definition::{TypeDef, TypeId};
