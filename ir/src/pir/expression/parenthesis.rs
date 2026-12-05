//! An expression between parentheses, each one a token with its comments.

use crate::location::{Span, Spanned};
use crate::pir::printer::Pretty;
use crate::printer::{AnnotateSymbol, DocBuilder};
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
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("(").annotate_symbol()
    }
}

impl<Builder> Pretty<Builder> for RParen
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(")").annotate_symbol()
    }
}
