//! Kernel IR: untyped, names resolved.
//!
//! Built from `sir` by the resolution: a file makes a `Module`, its
//! definitions (each one at the index of its id: `ExprId`, `TypeId`, its
//! module and its index in it) and its commands in order. A use is the id of
//! its definition alone (`Node<ExprId>`); its name is in the `Program`, the
//! modules resolved, so a module is printed with it (`In`, shown `a@0.3`).

pub mod command;
pub mod expression;
pub mod module;
pub mod program;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::common::Node;
pub use command::{Command, CommandKind, DefId, DefScope};
pub use expression::ExprScope;
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::{DefineExpr, ExprDef, ExprId};
pub use module::{Module, ModuleId};
pub use program::{In, PrettyIn, Program};
pub use ty::TypeScope;
pub use ty::definition::TypeStore;
pub use ty::definition::{TypeDef, TypeId};
pub use ty::{Type, TypeKind};

/// a scope of every definition, for the tests that build their uses by hand
#[cfg(test)]
pub(crate) struct AnyScope;

#[cfg(test)]
impl TypeScope for AnyScope {
    fn has_type(&self, _: TypeId) -> bool {
        true
    }
}

#[cfg(test)]
impl ExprScope for AnyScope {
    fn has_expr(&self, _: ExprId) -> bool {
        true
    }
}
