//! An output: a value an entry gives back, and the expression that makes it.

use crate::lir::{ExprId, Expression};
use crate::printer::{Annotation, DocBuilder, Pretty};
use pretty::RcDoc;

// ============================================================================
// Output
// ============================================================================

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
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        let name = format!("#{}", self.id);
        let expr = Builder::line().append(self.expr.pretty(b)).nest(2);
        let content = RcDoc::text(name)
            .annotate(Annotation::DefinitionVariable)
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate(Annotation::Symbol))
            .append(expr);
        RcDoc::text("eval")
            .annotate(Annotation::Keyword)
            .append(Builder::space())
            .append(content)
            .group()
    }
}
