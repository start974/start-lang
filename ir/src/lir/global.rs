use crate::lir::printer::{Ann, Pretty, comment, definition_variable, keyword, operator};
use crate::lir::{ExprId, Expression};
use crate::printer::DocBuilder;
use pretty::RcDoc;

// ============================================================================
// Global
// ============================================================================

/// global value: `global #id symbol := init`, its value computed once
#[derive(Debug, Clone, PartialEq)]
pub struct Global {
    /// the id of its definition in `tir`
    pub id: ExprId,
    /// name for debugging (`a`), never used to find the global
    pub symbol: String,
    pub init: Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// an item: `global #id (* symbol *) := init`
impl<Builder> Pretty<Builder> for Global
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        keyword("global")
            .append(Builder::space())
            .append(
                definition_variable(format!("#{}", self.id))
                    .append(Builder::space())
                    .append(comment(format!("(* {} *)", self.symbol)))
                    .append(Builder::space())
                    .append(operator(":="))
                    .append(Builder::line().append(self.init.pretty(b)).nest(2)),
            )
            .group()
    }
}
