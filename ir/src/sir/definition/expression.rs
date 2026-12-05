//! The definition of an expression: its documentation, its pattern, its type if written and its body.

use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateExpressionVariable, AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{self, Documentation, Pattern};
use pretty::RcDoc;

// ============================================================================
// Expression Definition
// ============================================================================

/// `pattern : ty := body`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub doc: Option<Documentation>,
    pub pattern: Pattern,
    pub ty: Option<sir::Type>,
    pub body: sir::Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// `pattern : T := body`
impl<Builder> Pretty<Builder> for Expression
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let ty = match &self.ty {
            Some(ty) => Builder::line()
                .append(RcDoc::text(":").annotate_symbol())
                .append(Builder::space())
                .append(ty.pretty(b))
                .nest(4)
                .group(),
            None => Builder::nil(),
        };
        self.pattern
            .pretty(b)
            .append(ty)
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(Builder::line().append(self.body.pretty(b).group()).nest(2))
    }
}
