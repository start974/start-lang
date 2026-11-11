use pp::pretty::*;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::common::BuiltinType;

// ============================================================================
// Type
// ============================================================================

/// a type unfolded, without span: a use of a type definition is replaced by
/// the type it stands for; the type of an expression (the span of a typed
/// node is the span of the node)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(BuiltinType),
}

impl Type {
    /// the builtin type
    pub fn builtin(&self) -> BuiltinType {
        match self {
            Type::Builtin(builtin) => *builtin,
        }
    }
}

/// a node of `tir` that has a type
pub trait Typed {
    /// its type
    fn ty(&self) -> &Type;
}

impl Pretty for Type {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Type::Builtin(builtin) => theme.ty_var(&builtin.source_name()),
        }
    }
}
