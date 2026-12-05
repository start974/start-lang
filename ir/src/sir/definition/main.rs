//! The definition of `main`: its documentation, its type as written and its body.

use crate::location::Span;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateExpressionVariable,
    AnnotateKeyword, AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable,
    DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{self, Documentation};
use pretty::RcDoc;

// ============================================================================
// Main Definition
// ============================================================================

/// `main : ty := body`, the entry point of a file of code, with the
/// documentation written before it: no name (it is `main`), the type as
/// written (the type checking decides which are fit for `main`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Main {
    pub doc: Option<Documentation>,
    /// the keyword `main`
    pub span: Span,
    pub ty: sir::Type,
    pub body: sir::Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// `main : T := body`
impl<Builder> Pretty<Builder> for Main
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("main")
            .annotate_keyword()
            .append(Builder::space())
            .append(RcDoc::text(":").annotate_symbol())
            .append(Builder::space())
            .append(self.ty.pretty(b))
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(Builder::line().append(self.body.pretty(b).group()).nest(2))
    }
}
