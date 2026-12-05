//! The definition of a type (`type_definition`): its name, `:=` and its type; and
//! the `type` that gives it (`Typedef`).

use crate::location::{Span, Spanned};
use crate::pir::definition::EqDef;
use crate::pir::printer::Pretty;
use crate::pir::{TypeName, ty};
use crate::printer::{
    AnnotateComment, AnnotateDocumentation, AnnotateKeyword, AnnotateSymbol, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Type Definition
// ============================================================================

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
// Keyword
// ============================================================================

/// the keyword `type`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for TypeDefinition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>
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

impl<Builder> Pretty<Builder> for Keyword
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("type").annotate_keyword()
    }
}
