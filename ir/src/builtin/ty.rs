use num_bigint::BigUint;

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
    /// every unsigned integer type
    pub const ALL: [Unsigned; 6] = [
        Unsigned::U8,
        Unsigned::U16,
        Unsigned::U32,
        Unsigned::U64,
        Unsigned::U128,
        Unsigned::Usize,
    ];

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

    /// the number of bytes of the type (for `usize`, the one of the host)
    pub fn size(self) -> usize {
        match self {
            Unsigned::U8 => size_of::<u8>(),
            Unsigned::U16 => size_of::<u16>(),
            Unsigned::U32 => size_of::<u32>(),
            Unsigned::U64 => size_of::<u64>(),
            Unsigned::U128 => size_of::<u128>(),
            Unsigned::Usize => size_of::<usize>(),
        }
    }

    /// whether the number of bits of `value` is at most the ones of the type:
    /// it fits
    pub fn holds(self, value: &BigUint) -> bool {
        value.bits() <= self.size() as u64 * 8
    }

    /// the smallest of `u8` … `u128` that holds `value` (never `usize`);
    /// none if it is above `u128::MAX`
    pub fn smallest(value: &BigUint) -> Option<Unsigned> {
        [
            Unsigned::U8,
            Unsigned::U16,
            Unsigned::U32,
            Unsigned::U64,
            Unsigned::U128,
        ]
        .into_iter()
        .find(|ty| ty.holds(value))
    }

    /// the largest value of the type (for `usize`, the one of the host)
    pub fn max(self) -> u128 {
        match self {
            Unsigned::U8 => u8::MAX.into(),
            Unsigned::U16 => u16::MAX.into(),
            Unsigned::U32 => u32::MAX.into(),
            Unsigned::U64 => u64::MAX.into(),
            Unsigned::U128 => u128::MAX,
            Unsigned::Usize => usize::MAX as u128,
        }
    }
}
