use crate::location::{Span, Spanned};
use crate::pir::Variable;
use crate::token::Token;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

/// payload of a builtin type token, shared with the other IRs
pub use crate::common::BuiltinType;

// ============================================================================
// Type
// ============================================================================
#[derive(Debug, Clone)]
pub enum Type {
    Builtin(Token<BuiltinType>),
    Variable(Variable),
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Type::Variable(var) => var.span(),
            Type::Builtin(builtin) => builtin.span(),
        }
    }
}
