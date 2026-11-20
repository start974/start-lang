/// a reserved word: never a name; only those the parser reads today, the
/// others of `doc/design/syntax.md` come with their syntax
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    // declarations
    Def,
    Type,
    // built-ins
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    Bool,
    Char,
    True,
    False,
}

impl Keyword {
    /// its text
    pub fn name(self) -> &'static str {
        match self {
            Keyword::Def => "def",
            Keyword::Type => "type",
            Keyword::U8 => "u8",
            Keyword::U16 => "u16",
            Keyword::U32 => "u32",
            Keyword::U64 => "u64",
            Keyword::U128 => "u128",
            Keyword::Usize => "usize",
            Keyword::Bool => "bool",
            Keyword::Char => "char",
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
