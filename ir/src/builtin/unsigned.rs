// ============================================================================
// Unsigned
// ============================================================================

/// an unsigned integer type, a keyword: `u8` … `usize`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unsigned {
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
}

impl Unsigned {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Unsigned::U8 => "u8",
            Unsigned::U16 => "u16",
            Unsigned::U32 => "u32",
            Unsigned::U64 => "u64",
            Unsigned::U128 => "u128",
            Unsigned::Usize => "usize",
        }
    }
}
