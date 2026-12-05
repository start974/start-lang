//! The queries of `sir`: `eval`, `typeof` and `help`, in a sandbox.

use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Query::Eval(expr) => RcDoc::text("eval")
                .annotate_keyword()
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Query::TypeOf(expr) => RcDoc::text("typeof")
                .annotate_keyword()
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Query::Help(var) => RcDoc::text("help")
                .annotate_keyword()
                .append(Builder::space())
                .append(RcDoc::text(var.value.as_str()).annotate_expression_variable())
                .group(),
        }
    }
}
