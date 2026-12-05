/// what is written in quotes and could not be a name: an operator, or a
/// command of a sandbox (`#` then its name, one token)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Colon,
    EqDef,
    LParen,
    RParen,
    Eval,
    Check,
    Help,
}

impl Symbol {
    /// the queries, in the order of the grammar
    pub const QUERIES: [Symbol; 3] = [Symbol::Eval, Symbol::Check, Symbol::Help];

    /// its text
    pub fn text(self) -> &'static str {
        match self {
            Symbol::Colon => ":",
            Symbol::EqDef => ":=",
            Symbol::LParen => "(",
            Symbol::RParen => ")",
            Symbol::Eval => "#eval",
            Symbol::Check => "#check",
            Symbol::Help => "#help",
        }
    }

    /// the query named `name`, without the `#`
    pub fn query(name: &str) -> Option<Self> {
        Self::QUERIES
            .into_iter()
            .find(|query| query.text()[1..] == *name)
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text())
    }
}
