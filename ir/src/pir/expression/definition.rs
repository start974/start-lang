use crate::location::{Span, Spanned};
use crate::pir::{Expression, Pattern, Type};
use crate::token::Token;

// ============================================================================
// Colon
// ============================================================================
#[derive(Debug, Clone)]
pub struct Colon;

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
