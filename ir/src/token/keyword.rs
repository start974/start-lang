/// a reserved word: never a name; only those the parser reads today, the
/// others of `doc/design/syntax.md` come with their syntax
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    // declarations
    Def,
    Type,
    // built-ins
    Nat,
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
            Keyword::Nat => "nat",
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
