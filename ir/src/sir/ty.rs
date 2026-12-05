//! The types of `sir`: a builtin type or a use of a type by its name.

use crate::location::Spanned;
use crate::printer::{AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder};
use crate::sir::Node;
use crate::sir::printer::Pretty;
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
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateTypeBuiltin<'x, Builder::Annot> + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Type::Builtin(t) => RcDoc::text(t.value.source_name()).annotate_type_builtin(),
            Type::Variable(var) => RcDoc::text(var.value.as_str()).annotate_type_variable(),
        }
    }
}
