use crate::kir::reference;
use crate::printer::DocBuilder;
use crate::tir::printer::{
    Ann, Pretty, definition_variable, expression_variable, keyword, type_variable,
};
use crate::tir::{ExprId, Names, Node, TypeId};
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

/// a definition by its id
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Command
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program, Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let names = *b.aux();
        match self {
            Command::DefineType(id) => keyword("define")
                .append(Builder::space())
                .append(type_variable(reference(names, *id)))
                .group(),
            Command::DefineExpr(id) => keyword("define")
                .append(Builder::space())
                .append(definition_variable(reference(names, *id)))
                .group(),
            Command::Eval(id) => keyword("eval")
                .append(Builder::space())
                .append(expression_variable(reference(names, *id)))
                .group(),
            Command::TypeOf(id) => keyword("typeof")
                .append(Builder::space())
                .append(expression_variable(reference(names, *id)))
                .group(),
            Command::HelpType(var) => keyword("help type")
                .append(Builder::space())
                .append(type_variable(reference(names, var.value)))
                .group(),
            Command::HelpExpr(var) => keyword("help expr")
                .append(Builder::space())
                .append(expression_variable(reference(names, var.value)))
                .group(),
        }
    }
}
