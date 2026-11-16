// ============================================================================
// Builtin Type
// ============================================================================

/// type known by the compiler, a keyword: `nat`, `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinType {
    /// natural numbers
    Nat,
    /// booleans
    Bool,
    /// characters
    Char,
}

impl BuiltinType {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            BuiltinType::Nat => "nat",
            BuiltinType::Bool => "bool",
            BuiltinType::Char => "char",
        }
    }
}

/// printed as written in the source
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_type_names() {
        assert_eq!(BuiltinType::Nat.source_name(), "nat");
        assert_eq!(BuiltinType::Bool.source_name(), "bool");
        assert_eq!(BuiltinType::Char.source_name(), "char");
    }
}
