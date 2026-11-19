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
