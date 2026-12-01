use crate::printer::DocBuilder;
use crate::sir::printer::{Ann, Pretty, operator, type_variable};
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        type_variable(self.name.value.as_str())
            .append(Builder::space())
            .append(operator(":="))
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
