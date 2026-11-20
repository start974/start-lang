// ============================================================================
// Builtin Type
// ============================================================================

/// type known by the compiler, a keyword: `u8` … `usize`, `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinType {
    /// unsigned integer of 8 bits
    U8,
    /// unsigned integer of 16 bits
    U16,
    /// unsigned integer of 32 bits
    U32,
    /// unsigned integer of 64 bits
    U64,
    /// unsigned integer of 128 bits
    U128,
    /// unsigned integer of the size of a pointer
    Usize,
    /// booleans
    Bool,
    /// characters
    Char,
}

impl BuiltinType {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            BuiltinType::U8 => "u8",
            BuiltinType::U16 => "u16",
            BuiltinType::U32 => "u32",
            BuiltinType::U64 => "u64",
            BuiltinType::U128 => "u128",
            BuiltinType::Usize => "usize",
            BuiltinType::Bool => "bool",
            BuiltinType::Char => "char",
        }
    }
}
