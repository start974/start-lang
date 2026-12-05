//! The queries of `sir`: `eval`, `typeof` and `help`, in a sandbox.

use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::{Expression, Node};
use pretty::RcDoc;

// ============================================================================
// Query
// ============================================================================

/// what a sandbox asks: the value of an expression, its type, or the help of a name
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    Eval(Expression),
    TypeOf(Expression),
    /// the name asked for
    Help(Node<String>),
}

// ============================================================================
// Printing
// ============================================================================

/// its keyword and its content
impl<Builder> Pretty<Builder> for Query
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Query::Eval(expr) => RcDoc::text("eval")
                .annotate(Annotation::Keyword)
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Query::TypeOf(expr) => RcDoc::text("typeof")
                .annotate(Annotation::Keyword)
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Query::Help(var) => RcDoc::text("help")
                .annotate(Annotation::Keyword)
                .append(Builder::space())
                .append(RcDoc::text(var.value.as_str()).annotate(Annotation::ExpressionVariable))
                .group(),
        }
    }
}
