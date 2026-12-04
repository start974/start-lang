use crate::location::{Span, Spanned};
use crate::pir::definition;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `main`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Main
// ============================================================================

/// `main : u8 := body`
#[derive(Debug)]
pub struct Main {
    pub keyword: Token<Keyword>,
    pub def: Box<definition::Main>,
}

impl Spanned for Main {
    fn span(&self) -> Span {
        self.keyword.span() + self.def.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Keyword
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("main").annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Main
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        // the comments before the keyword are out of the group: the break after them is a line break
        self.keyword.pretty_leading(b).append(
            self.keyword
                .value
                .pretty(b)
                .append(self.keyword.pretty_trailing(b))
                .append(Builder::space())
                .append(self.def.pretty(b).nest(2))
                .group(),
        )
    }
}
