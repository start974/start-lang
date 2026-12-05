//! The definition of a type: its documentation, its name and its type.

use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::{Documentation, Node, ty};
use pretty::RcDoc;

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    pub doc: Option<Documentation>,
    pub name: Node<String>,
    pub ty: ty::Type,
}

// ============================================================================
// Printing
// ============================================================================

/// `N := T`
impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::text(self.name.value.as_str())
            .annotate(Annotation::TypeVariable)
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate(Annotation::Symbol))
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
