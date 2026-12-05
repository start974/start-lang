//! A global: a definition of a module, named by the id of its definition in `tir`.

use crate::lir::{ExprId, Expression};
use crate::printer::{Annotation, DocBuilder, Pretty};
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
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        let name = format!("#{}", self.id);
        let symbol = format!("(* {} *)", self.symbol);
        let init = Builder::line().append(self.init.pretty(b)).nest(2);
        let content = RcDoc::text(name)
            .annotate(Annotation::DefinitionVariable)
            .append(Builder::space())
            .append(RcDoc::text(symbol).annotate(Annotation::Comment))
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate(Annotation::Symbol))
            .append(init);
        RcDoc::text("global")
            .annotate(Annotation::Keyword)
            .append(Builder::space())
            .append(content)
            .group()
    }
}
