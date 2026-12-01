use crate::location::{Span, Spanned};
pub use crate::pir::expression::definition::EqDef;
use crate::pir::printer::Pretty;
use crate::pir::{TypeName, ty};
use crate::printer::{
    AnnotateComment, AnnotateDocumentation, AnnotateOperator, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use pretty::RcDoc;

#[derive(Debug)]
pub struct TypeDefinition {
    pub name: Token<TypeName>,
    pub eq_def: Token<EqDef>,
    pub ty: ty::Type,
}

impl Spanned for TypeDefinition {
    fn span(&self) -> Span {
        self.name.span() + self.ty.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for TypeDefinition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        self.name
            .pretty(b)
            .append(Builder::space())
            .append(self.eq_def.pretty(b))
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
