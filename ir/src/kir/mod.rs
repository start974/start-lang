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
mod state;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::common::Node;
pub use command::{Command, CommandKind, DefId};
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::{ExprDef, ExprId, ExprStore};
pub use module::{Module, ModuleId};
pub use program::{In, PrettyIn, Program};
use state::State;
pub use ty::definition::TypeStore;
pub use ty::definition::{TypeDef, TypeId};
pub use ty::{Type, TypeKind};

/// the definitions visible where a use is built, of any kind of id
/// (`ExprId`, `TypeId`, `DefId`): a use is only made of an id of its scope. An
/// id outside it is a bug of the caller (ids are made by `kir` only), so the
/// constructors of the uses panic on it
pub trait Scope<Id> {
    /// whether `id` is a definition of the scope
    fn has(&self, id: Id) -> bool;
}

/// a scope of both kinds has the definitions of any kind
impl<S> Scope<DefId> for S
where
    S: Scope<ExprId> + Scope<TypeId>,
{
    fn has(&self, id: DefId) -> bool {
        match id {
            DefId::Expr(id) => self.has(id),
            DefId::Type(id) => self.has(id),
        }
    }
}

/// an item with a documentation (a module, a definition), empty by default
pub trait Documented {
    /// its documentation, empty when there is none
    fn doc(&self) -> &Documentation;

    /// documented by `doc`, replacing its documentation
    fn set_doc(&mut self, doc: Documentation);

    /// documented by `doc`, replacing its documentation
    fn with_doc(mut self, doc: Documentation) -> Self
    where
        Self: Sized,
    {
        self.set_doc(doc);
        self
    }
}

/// a store whose items, of any kind of id (`ModuleId`, `ExprId`, `TypeId`,
/// `DefId`), are documented by their id
pub trait DocumentedStore<Id> {
    /// the item `id` documented by `doc`, replacing its documentation
    fn set_doc_of(&mut self, id: Id, doc: Documentation);

    /// the item `id` documented by `doc`, replacing its documentation
    fn with_doc_of(mut self, id: Id, doc: Documentation) -> Self
    where
        Self: Sized,
    {
        self.set_doc_of(id, doc);
        self
    }
}

/// an item with a name (a module, a definition)
pub trait Named {
    /// its name
    fn name(&self) -> &str;
}

/// a store whose items, of any kind of id, are named by their id
pub trait NamedStore<Id> {
    /// the name of the item `id`
    fn name_of(&self, id: Id) -> &str;
}

/// a scope of every definition, for the tests that build their uses by hand
#[cfg(test)]
pub(crate) struct AnyScope;

#[cfg(test)]
impl Scope<TypeId> for AnyScope {
    fn has(&self, _: TypeId) -> bool {
        true
    }
}

#[cfg(test)]
impl Scope<ExprId> for AnyScope {
    fn has(&self, _: ExprId) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the types of the module `0` only, every expression
    struct Types;

    impl Scope<TypeId> for Types {
        fn has(&self, id: TypeId) -> bool {
            id.parent == ModuleId(0)
        }
    }

    impl Scope<ExprId> for Types {
        fn has(&self, _: ExprId) -> bool {
            true
        }
    }

    #[test]
    fn a_definition_of_any_kind_by_its_own_scope() {
        let ty = |parent| TypeId { parent, item: 0 };
        let expr = ExprId {
            parent: ModuleId(1),
            item: 0,
        };
        assert!(Types.has(DefId::from(ty(ModuleId(0)))));
        assert!(!Types.has(DefId::from(ty(ModuleId(1)))));
        assert!(Types.has(DefId::from(expr)));
    }
}
