//! The definition of a type (`type_definition`): its name, `:=` and its type; and
//! the `type` that gives it (`Typedef`).

use crate::location::{Span, Spanned};
use crate::pir::definition::EqDef;
use crate::pir::{TypeName, ty};
use crate::printer::{Annotation, DocBuilder, Pretty};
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
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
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
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::text("type").annotate(Annotation::Keyword)
    }
}
