use super::Unsigned;

// ============================================================================
// Builtin Type
// ============================================================================

/// type known by the compiler, a keyword: `u8` … `usize`, `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinType {
    /// unsigned integers
    Unsigned(Unsigned),
    /// booleans
    Bool,
    /// characters
    Char,
}

impl BuiltinType {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            BuiltinType::Unsigned(unsigned) => unsigned.source_name(),
            BuiltinType::Bool => "bool",
            BuiltinType::Char => "char",
        }
    }
}

impl From<Unsigned> for BuiltinType {
    fn from(unsigned: Unsigned) -> BuiltinType {
        BuiltinType::Unsigned(unsigned)
    }
}
