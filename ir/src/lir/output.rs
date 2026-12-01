use crate::lir::printer::Pretty;
use crate::lir::{ExprId, Expression};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber, AnnotateOperator, DocBuilder,
};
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let name = format!("#{}", self.id);
        let expr = Builder::line().append(self.expr.pretty(b)).nest(2);
        let content = RcDoc::text(name)
            .annotate_definition_variable()
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_operator())
            .append(expr);
        RcDoc::text("eval")
            .annotate_keyword()
            .append(Builder::space())
            .append(content)
            .group()
    }
}
