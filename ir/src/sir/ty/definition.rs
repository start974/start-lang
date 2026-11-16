use crate::sir::{Documentation, Node, ty};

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
