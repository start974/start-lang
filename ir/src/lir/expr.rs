//! The expressions of `lir`: a literal or a use of a global.

use crate::lir::{ExprId, Literal};
use crate::printer::{Annotation, DocBuilder, Pretty};
use pretty::RcDoc;

// ============================================================================
// Expression
// ============================================================================

/// expression of a global or of `main`: a literal, or the value of a global
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// literal value
    Literal(Literal),
    /// value of a global, defined before
    Global(ExprId),
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Expression::Literal(c) => c.pretty(b),
            Expression::Global(id) => {
                let name = format!("#{id}");
                RcDoc::text(name).annotate(Annotation::ExpressionVariable)
            }
        }
    }
}
