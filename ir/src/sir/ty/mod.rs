use crate::location::Spanned;
use crate::printer::DocBuilder;
use crate::sir::Node;
use crate::sir::printer::{Ann, Builder as _, Pretty};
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
    Builder: DocBuilder<Ann>,
{
    type Ann = Ann;

    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Type::Builtin(t) => Builder::type_builtin(t.value.source_name()),
            Type::Variable(var) => Builder::type_variable(var.value.as_str()),
        }
    }
}
