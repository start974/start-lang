use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateExpressionVariable, AnnotateNumber, AnnotateOperator, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Documentation, Expression, Pattern, Type};
use pretty::RcDoc;

// ============================================================================
// Expression Definition
// ============================================================================

/// `pattern : ty := body`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionDefinition {
    pub doc: Option<Documentation>,
    pub pattern: Pattern,
    pub ty: Option<Type>,
    pub body: Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// `pattern : T := body`
impl<Builder> Pretty<Builder> for ExpressionDefinition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateOperator<'x, Builder::Annot>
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
                .append(RcDoc::text(":").annotate_operator())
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
            .append(RcDoc::text(":=").annotate_operator())
            .append(Builder::line().append(self.body.pretty(b).group()).nest(2))
    }
}
