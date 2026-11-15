//! Typed IR: the modules of `kir`, typed.
//!
//! Built from `kir` by `type_checking`: the same `Module` (its definitions, each one
//! at the index of its id, and the commands of `kir` as they are), each
//! expression with its type. A use is the id of its definition alone; a
//! module is printed with the names (`In`, shown `a@0.3`). Without error:
//! a type given to a definition is kept as given (`TypeAnnotation`, what a
//! `Help` shows), compatible with its body in a `TypeEnv`; the type of an
//! expression is unfolded: never a use of a type definition.

pub mod command;
pub mod expression;
pub mod module;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::kir::{
    Constant, Documented, ExprId, In, ModuleId, Name, NameKind, Named, NamedStore, Names, Node,
    PrettyIn, Scope, TypeId,
};
pub use command::Command;
pub use expression::Expression;
pub use expression::definition::{ExprDef, ExprHelp};
pub use module::Module;
pub use ty::definition::{TypeDef, TypeHelp};
pub use ty::{Mismatch, Type, TypeAnnotation, TypeEnv, Typed};
