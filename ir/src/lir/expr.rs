use crate::lir::printer::Pretty;
use crate::lir::{Constant, ExprId};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateExpressionVariable,
    AnnotateNumber, DocBuilder,
};
use pretty::RcDoc;

// ============================================================================
// Expression
// ============================================================================

/// expression of a global or of `main`: a constant, or the value of a global
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// constant value
    Constant(Constant),
    /// value of a global, defined before
    Global(ExprId),
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Expression::Constant(c) => c.pretty(b),
            Expression::Global(id) => {
                let name = format!("#{id}");
                RcDoc::text(name).annotate_expression_variable()
            }
        }
    }
}
