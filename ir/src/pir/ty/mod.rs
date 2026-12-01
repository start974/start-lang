use crate::location::Spanned;
use crate::pir::Variable;
use crate::pir::printer::{Ann, Pretty, name, token, type_builtin};
use crate::printer::DocBuilder;
use crate::token::Token;
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Type::Variable(var) => name(var, Ann::TypeVariable),
            Type::Builtin(builtin) => {
                token(builtin, type_builtin(builtin.value.source_name()), true)
            }
        }
    }
}
