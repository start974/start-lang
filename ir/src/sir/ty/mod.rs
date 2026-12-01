use crate::location::Spanned;
use crate::printer::DocBuilder;
use crate::sir::Node;
use crate::sir::printer::{Ann, Pretty, type_builtin, type_variable};
use pretty::RcDoc;

pub mod definition;

pub use crate::builtin::Type as BuiltinType;

// ============================================================================
// Type
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Type {
    Builtin(Node<BuiltinType>),
    /// use of a type name, not resolved
    Variable(Node<String>),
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
            Type::Builtin(t) => type_builtin(t.value.source_name()),
            Type::Variable(var) => type_variable(var.value.as_str()),
        }
    }
}
