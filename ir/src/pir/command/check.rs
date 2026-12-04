use crate::location::{Span, Spanned};
use crate::pir::Expression;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::{Symbol, Token};
use pretty::RcDoc;

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `#check`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Check
// ============================================================================

/// `#check expr`
#[derive(Debug)]
pub struct Check {
    pub keyword: Token<Keyword>,
    pub expr: Box<Expression>,
}

impl Spanned for Check {
    fn span(&self) -> Span {
        self.keyword.span() + self.expr.span()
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
        RcDoc::text(Symbol::Check.to_string()).annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Check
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
                .append(Builder::softline())
                .append(self.expr.pretty(b).nest(2))
                .group(),
        )
    }
}
