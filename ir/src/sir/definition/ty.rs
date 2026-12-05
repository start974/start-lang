//! The definition of a type: its documentation, its name and its type.

use crate::printer::{AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder};
use crate::sir::printer::Pretty;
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.name.value.as_str())
            .annotate_type_variable()
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
