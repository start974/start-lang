use crate::location::Spanned;
use crate::pir::Variable;
use crate::token::Token;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

/// payload of a builtin type token, shared with the other IRs
pub use crate::builtin::{Float, Signed, Type as BuiltinType, Unsigned};

// ============================================================================
// Type
// ============================================================================
#[derive(Debug, Clone, Spanned)]
pub enum Type {
    Builtin(Token<BuiltinType>),
    Variable(Variable),
}
