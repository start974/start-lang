//! The keywords: the reserved words, never a name.

// ============================================================================
// Keyword
// ============================================================================

/// a reserved word: never a name; only those the parser reads today, the
/// others of `doc/design/syntax.md` come with their syntax
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    // declarations
    Def,
    Type,
    Main,
    // built-in types: signed integers
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    // built-in types: unsigned integers
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    // built-in types: floating-point numbers
    F32,
    F64,
    // built-in types: others
    Bool,
    Char,
    // built-in literals
    True,
    False,
}

impl Keyword {
    /// its text
    pub fn name(self) -> &'static str {
        match self {
            // declarations
            Keyword::Def => "def",
            Keyword::Type => "type",
            Keyword::Main => "main",
            // built-in types: signed integers
            Keyword::I8 => "i8",
            Keyword::I16 => "i16",
            Keyword::I32 => "i32",
            Keyword::I64 => "i64",
            Keyword::I128 => "i128",
            Keyword::Isize => "isize",
            // built-in types: unsigned integers
            Keyword::U8 => "u8",
            Keyword::U16 => "u16",
            Keyword::U32 => "u32",
            Keyword::U64 => "u64",
            Keyword::U128 => "u128",
            Keyword::Usize => "usize",
            // built-in types: floating-point numbers
            Keyword::F32 => "f32",
            Keyword::F64 => "f64",
            // built-in types: others
            Keyword::Bool => "bool",
            Keyword::Char => "char",
            // built-in literals
            Keyword::True => "true",
            Keyword::False => "false",
        }
    }
}

impl std::fmt::Display for Keyword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}
