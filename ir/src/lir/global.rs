//! A global: a definition of a module, named by the id of its definition in `tir`.

use crate::lir::printer::Pretty;
use crate::lir::{ExprId, Expression};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, DocBuilder,
};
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
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let name = format!("#{}", self.id);
        let symbol = format!("(* {} *)", self.symbol);
        let init = Builder::line().append(self.init.pretty(b)).nest(2);
        let content = RcDoc::text(name)
            .annotate_definition_variable()
            .append(Builder::space())
            .append(RcDoc::text(symbol).annotate_comment())
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(init);
        RcDoc::text("global")
            .annotate_keyword()
            .append(Builder::space())
            .append(content)
            .group()
    }
}
