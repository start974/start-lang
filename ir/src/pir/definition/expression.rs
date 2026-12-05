//! The definitions of an expression (`expression_definition`): its name, its optional type,
//! `:=` and its body; and the `def` that gives it (`Def`).

use crate::location::{Span, Spanned};
use crate::pir;
use crate::pir::Pattern;
use crate::pir::expression::Colon;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Eq Def
// ============================================================================
#[derive(Debug, Clone)]
pub struct EqDef;

// ============================================================================
// Optional Type
// ============================================================================
#[derive(Debug)]
pub struct TypedBy {
    pub colon: Token<Colon>,
    pub ty: pir::Type,
}

// ============================================================================
// Expression Definition
// ============================================================================
#[derive(Debug)]
pub struct ExpressionDefinition {
    pub pattern: Pattern,
    pub typed_by: Option<TypedBy>,
    pub eq_def: Token<EqDef>,
    pub body: pir::Expression,
}

impl Spanned for ExpressionDefinition {
    fn span(&self) -> Span {
        self.pattern.span() + self.body.span()
    }
}

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `def`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for EqDef
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(":=").annotate_symbol()
    }
}

impl<Builder> Pretty<Builder> for TypedBy
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        self.colon
            .pretty(b)
            .append(Builder::softline())
            .append(self.ty.pretty(b))
    }
}

impl<Builder> Pretty<Builder> for ExpressionDefinition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let typed_by = match &self.typed_by {
            Some(typed_by) => Builder::softline()
                .append(typed_by.pretty(b))
                .group()
                .nest(2),
            None => Builder::nil(),
        };
        self.pattern
            .pretty(b)
            .append(typed_by)
            .append(Builder::space())
            .append(self.eq_def.pretty(b))
            .append(Builder::softline().append(self.body.pretty(b).group()))
    }
}

impl<Builder> Pretty<Builder> for Keyword
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("def").annotate_keyword()
    }
}
