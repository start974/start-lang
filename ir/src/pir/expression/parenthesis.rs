use crate::location::{Span, Spanned};
use crate::pir::printer::{Ann, Pretty, operator};
use crate::printer::DocBuilder;
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// LParen
// ============================================================================
#[derive(Debug, Clone)]
pub struct LParen;

// ============================================================================
// RParen
// ============================================================================
#[derive(Debug, Clone)]
pub struct RParen;

// ============================================================================
// Parenthesized
// ============================================================================
#[derive(Debug, Clone)]
pub struct Paren<T> {
    pub l_paren: Token<LParen>,
    pub inner: T,
    pub r_paren: Token<RParen>,
}

impl<T> Spanned for Paren<T> {
    fn span(&self) -> Span {
        self.l_paren.span() + self.r_paren.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for LParen
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        operator("(")
    }
}

impl<Builder> Pretty<Builder> for RParen
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        operator(")")
    }
}
