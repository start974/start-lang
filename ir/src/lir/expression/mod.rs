use crate::lir::printer::{Ann, Pretty, expression_variable};
use crate::lir::{Constant, ExprId};
use crate::printer::DocBuilder;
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

/// the constants are the ones of `tir`: `lir` prints them with its own
/// annotations
impl<Builder> Pretty<Builder> for Constant
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        self.pretty_as(b, Ann::Boolean, Ann::Number, Ann::Decimal, Ann::Character)
    }
}

impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Expression::Constant(c) => c.pretty(b),
            Expression::Global(id) => expression_variable(format!("#{id}")),
        }
    }
}
