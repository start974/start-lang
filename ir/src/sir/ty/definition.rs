use crate::sir::{Documentation, Node, ty};
use pp::pretty::*;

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

/// without its documentation (printed by the file)
impl Pretty for TypeDefinition {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        theme
            .ty_var(&self.name.value)
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(
                Doc::softline()
                    .append(self.ty.pretty(theme).group())
                    .nest(2),
            )
    }
}
