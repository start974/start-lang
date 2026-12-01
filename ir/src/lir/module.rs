use crate::lir::printer::{Ann, Pretty, comment, definition_variable, keyword, operator};
use crate::lir::{ExprId, Expression, Global};
use crate::printer::DocBuilder;
use pretty::RcDoc;

// ============================================================================
// Module
// ============================================================================

/// the code of a module: its globals in topological order, each one after
/// the globals it uses (of this module or of a previous one); then `main`,
/// the values to get back at the end, in the order of the commands
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub globals: Vec<Global>,
    pub main: Vec<Output>,
}

/// a value to get back at the end: `expr`, the expression of the `Eval`
/// `id` of `tir`
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub id: ExprId,
    pub expr: Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// an item: `eval #id := expr`
impl<Builder> Pretty<Builder> for Output
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        keyword("eval")
            .append(Builder::space())
            .append(
                definition_variable(format!("#{}", self.id))
                    .append(Builder::space())
                    .append(operator(":="))
                    .append(Builder::line().append(self.expr.pretty(b)).nest(2)),
            )
            .group()
    }
}

/// its sections `definitions` and `main`, a blank line between them
impl<Builder> Pretty<Builder> for Module
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        self.globals
            .iter()
            .map(|global| global.pretty(b))
            .fold(comment("(* --- definitions --- *)"), |doc, item| {
                doc.append(Builder::hardline()).append(item)
            })
            .append(Builder::hardline())
            .append(Builder::hardline())
            .append(
                self.main
                    .iter()
                    .map(|output| output.pretty(b))
                    .fold(comment("(* --- main --- *)"), |doc, item| {
                        doc.append(Builder::hardline()).append(item)
                    }),
            )
    }
}
