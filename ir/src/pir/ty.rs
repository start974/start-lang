//! The types of `pir`: a builtin type or a use of a type name.

use crate::location::Spanned;
use crate::pir::TypeName;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Token;
use pretty::RcDoc;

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
    Variable(Token<TypeName>),
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Type::Variable(var) => var.pretty(b),
            Type::Builtin(builtin) => builtin.pretty(b),
        }
    }
}
