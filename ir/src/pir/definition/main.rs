use crate::builtin::Type as BuiltinType;
use crate::location::{Span, Spanned};
use crate::pir;
use crate::pir::definition::expression::EqDef;
use crate::pir::expression::Colon;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDocumentation,
    AnnotateExpressionVariable, AnnotateNumber, AnnotateOperator, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Main Definition
// ============================================================================

/// `: u8 := body`, what follows `main`: no name (the keyword is it), the
/// type is the one token `u8`
#[derive(Debug)]
pub struct Main {
    pub colon: Token<Colon>,
    pub ty: Token<BuiltinType>,
    pub eq_def: Token<EqDef>,
    pub body: pir::Expression,
}

impl Spanned for Main {
    fn span(&self) -> Span {
        self.colon.span() + self.body.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Main
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateOperator<'x, Builder::Annot>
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
        self.colon
            .pretty(b)
            .append(Builder::softline())
            .append(self.ty.pretty(b))
            .append(Builder::space())
            .append(self.eq_def.pretty(b))
            .append(Builder::softline().append(self.body.pretty(b).group()))
    }
}
