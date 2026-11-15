use crate::tir::{ExprId, Node, TypeId};

// ============================================================================
// Command
// ============================================================================

/// a command of `tir`, as in `kir`: every one checked, none left out; a
/// definition, an `Eval` or a `TypeOf` is of the module (`Module::command`),
/// a `Help` of a definition in scope. No span: what was written is in `pir`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// the place of the type definition in the order of the commands; the
    /// definition itself is in the `Module`
    DefineType(TypeId),
    /// the place of the expression definition, as `DefineType`
    DefineExpr(ExprId),
    /// the expression to evaluate: a definition of the module, of a fresh
    /// name
    Eval(ExprId),
    /// the expression to type, as `Eval`
    TypeOf(ExprId),
    /// the type definition asked for, at the span of its name
    HelpType(Node<TypeId>),
    /// the expression definition asked for, as `HelpType`
    HelpExpr(Node<ExprId>),
}
