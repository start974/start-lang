use crate::kir::{ExprId, ExprScope, Expression, ModuleId, Node, TypeId, TypeScope};
use crate::location::{Span, Spanned};
use std::fmt;

// ============================================================================
// Definition Identifiers
// ============================================================================

/// any definition, for `Define` and `Help`: types and expressions share one
/// namespace
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefId {
    Type(TypeId),
    Expr(ExprId),
}

impl DefId {
    /// the module of the definition
    pub fn module(&self) -> ModuleId {
        match self {
            DefId::Type(id) => id.parent,
            DefId::Expr(id) => id.parent,
        }
    }
}

impl From<ExprId> for DefId {
    fn from(id: ExprId) -> Self {
        DefId::Expr(id)
    }
}

impl From<TypeId> for DefId {
    fn from(id: TypeId) -> Self {
        DefId::Type(id)
    }
}

impl fmt::Display for DefId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DefId::Type(id) => id.fmt(f),
            DefId::Expr(id) => id.fmt(f),
        }
    }
}

/// the definitions of any kind visible where a `Help` is built: as
/// `TypeScope`, an id outside it panics
pub trait DefScope
where
    Self: TypeScope + ExprScope,
{
    /// whether `id` is a definition of the scope
    fn has(&self, id: DefId) -> bool {
        match id {
            DefId::Type(id) => self.has_type(id),
            DefId::Expr(id) => self.has_expr(id),
        }
    }
}

// ============================================================================
// Command Kind
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandKind {
    /// the place of the definition in the order of the commands; the
    /// definition itself is in the `Module`
    Define(DefId),
    Eval(Expression),
    TypeOf(Expression),
    /// the definition asked for
    Help(Node<DefId>),
}

// ============================================================================
// Command
// ============================================================================

/// command, with the span of the source it comes from
/// (keyword and final dot included)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub kind: CommandKind,
    pub span: Span,
}

impl Spanned for Command {
    fn span(&self) -> Span {
        self.span
    }
}
