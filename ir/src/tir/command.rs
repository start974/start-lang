//! The commands of `tir`, as in `kir`: every one checked.

use crate::kir::reference;
use crate::printer::{
    AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateKeyword, AnnotateTypeVariable,
    DocBuilder,
};
use crate::tir::printer::Pretty;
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
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self {
            Command::DefineType(id) => {
                let name = reference(names, *id);
                RcDoc::text("define")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_type_variable())
                    .group()
            }
            Command::DefineExpr(id) => {
                let name = reference(names, *id);
                RcDoc::text("define")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_definition_variable())
                    .group()
            }
            Command::Eval(id) => {
                let name = reference(names, *id);
                RcDoc::text("eval")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
            Command::TypeOf(id) => {
                let name = reference(names, *id);
                RcDoc::text("typeof")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
            Command::HelpType(var) => {
                let name = reference(names, var.value);
                RcDoc::text("help type")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_type_variable())
                    .group()
            }
            Command::HelpExpr(var) => {
                let name = reference(names, var.value);
                RcDoc::text("help expr")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
        }
    }
}
