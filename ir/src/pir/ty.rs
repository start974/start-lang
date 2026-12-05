//! The types of `pir`: a builtin type or a use of a type name.

use crate::location::Spanned;
use crate::pir::TypeName;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateComment, AnnotateDocumentation, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Type::Variable(var) => var.pretty(b),
            Type::Builtin(builtin) => builtin.pretty(b),
        }
    }
}
