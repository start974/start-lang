//! Typed IR: the modules of `kir`, typed.
//!
//! Built from `kir` by `type_checking`: the same `Module` (its definitions, each one
//! at the index of its id, and the commands of `kir` as they are), each
//! expression with its type. A use is the id of its definition alone; a
//! module is printed with the names (`In`, shown `a@0.3`). Its type
//! definitions are those of `kir`, as written; the type of an expression is
//! unfolded: never a use of a type definition.

pub mod expression;
pub mod module;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::kir::{
    Command, CommandKind, Constant, Documented, ExprId, In, ModuleId, Name, Named, NamedStore,
    Names, Node, PrettyIn, Scope, TypeDef, TypeHelp, TypeId,
};
pub use expression::definition::ExprDef;
pub use expression::{Expression, ExpressionKind};
pub use module::Module;
pub use ty::{Type, Typed};
