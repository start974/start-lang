//! The types of `sir`: a builtin type or a use of a type by its name.

use crate::location::Spanned;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::Node;
use pretty::RcDoc;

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
    Builder: DocBuilder,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Type::Builtin(t) => {
                RcDoc::text(t.value.source_name()).annotate(Annotation::TypeBuiltin)
            }
            Type::Variable(var) => {
                RcDoc::text(var.value.as_str()).annotate(Annotation::TypeVariable)
            }
        }
    }
}
