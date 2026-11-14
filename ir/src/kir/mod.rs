//! Kernel IR: untyped, names resolved.
//!
//! Built from `sir` by the resolution: a file makes a `Module`, its
//! definitions (each one at the index of its id: `ExprId`, `TypeId`, its
//! module and its index in it) and its commands in order. A use is the id of
//! its definition alone (`Node<ExprId>`); its name is in the module that
//! defines it, so a module is printed with the names (`In`, shown `a@0.3`).

pub mod command;
pub mod dependencies;
pub mod expression;
pub mod module;
mod state;
pub mod ty;

pub use crate::common::Documentation;
pub use crate::common::Node;
pub use command::{Command, CommandKind};
pub use dependencies::Dependencies;
pub use expression::Expression;
pub use expression::ExpressionKind;
pub use expression::constant::Constant;
pub use expression::definition::{ExprDef, ExprHelp, ExprId, ExprStore, Name};
pub use module::{Cycle, Module, ModuleId, Order};
use pp::pretty::*;
use state::State;
pub use ty::definition::TypeStore;
pub use ty::definition::{TypeDef, TypeHelp, TypeId};
pub use ty::{Type, TypeKind};

/// a definition of either kind: a vertex of the dependency graph of its
/// module (`Module::deps`, `Module::order`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefId {
    Expr(ExprId),
    Type(TypeId),
}

/// the definitions visible where a use is built, of any kind of id
/// (`ExprId`, `TypeId`): a use is only made of an id of its scope. An
/// id outside it is a bug of the caller (ids are made by `kir` only), so the
/// constructors of the uses panic on it
pub trait Scope<Id> {
    /// whether `id` is a definition of the scope
    fn has(&self, id: Id) -> bool;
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

/// a store whose items, of any kind of id (`ModuleId`, `ExprId`, `TypeId`), are documented by their id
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

/// the names of the definitions of either kind, to print the uses
pub trait Names: NamedStore<ExprId> + NamedStore<TypeId> {}

impl<T> Names for T where T: NamedStore<ExprId> + NamedStore<TypeId> + ?Sized {}

/// a use of the definition `id`: `name@id`
pub fn reference<N, Id>(names: &N, id: Id) -> String
where
    N: NamedStore<Id> + ?Sized,
    Id: Copy + std::fmt::Display,
{
    format!("{}@{id}", names.name_of(id))
}

// ============================================================================
// Printing
// ============================================================================

/// printed with `names`: a use only has the id of its definition, its name
/// is there
pub trait PrettyIn {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a>;
}

/// `value`, to print with `names`
pub struct In<'a, T> {
    pub value: &'a T,
    pub names: &'a dyn Names,
}

impl<T> Pretty for In<'_, T>
where
    T: PrettyIn,
{
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        self.value.pretty_in(self.names, theme)
    }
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
