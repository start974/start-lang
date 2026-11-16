use crate::location::{Span, Spanned};
use crate::pir::operator::{LParen, RParen};
use crate::token::Token;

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
