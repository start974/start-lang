use crate::printer::{AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder};
use crate::sir::printer::Pretty;
use crate::sir::{Documentation, Node, ty};
use pretty::RcDoc;

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDefinition {
    pub doc: Option<Documentation>,
    pub name: Node<String>,
    pub ty: ty::Type,
}

// ============================================================================
// Printing
// ============================================================================

/// `N := T`
impl<Builder> Pretty<Builder> for TypeDefinition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.name.value.as_str())
            .annotate_type_variable()
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_operator())
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
