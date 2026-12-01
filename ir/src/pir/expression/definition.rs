use crate::location::{Span, Spanned};
use crate::pir::expression::Colon;
use crate::pir::printer::{Ann, Pretty, node, operator};
use crate::pir::{Expression, Pattern, Type};
use crate::printer::DocBuilder;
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
    pub ty: Type,
}

// ============================================================================
// Expression Definition
// ============================================================================
#[derive(Debug)]
pub struct ExpressionDefinition {
    pub pattern: Pattern,
    pub typed_by: Option<TypedBy>,
    pub eq_def: Token<EqDef>,
    pub body: Expression,
}

impl Spanned for ExpressionDefinition {
    fn span(&self) -> Span {
        self.pattern.span() + self.body.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for EqDef
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        operator(":=")
    }
}

impl<Builder> Pretty<Builder> for TypedBy
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        node(b, &self.colon)
            .append(Builder::softline())
            .append(self.ty.pretty(b))
    }
}

impl<Builder> Pretty<Builder> for ExpressionDefinition
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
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
            .append(node(b, &self.eq_def))
            .append(Builder::softline().append(self.body.pretty(b).group()))
    }
}
