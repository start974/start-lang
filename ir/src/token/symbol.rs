/// what is written in quotes and could not be a name: an operator, or a
/// command of a sandbox (`#` then its name, one token)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Colon,
    EqDef,
    LParen,
    RParen,
    Minus,
    Eval,
    Check,
    Help,
}

impl Symbol {
    /// the commands, in the order of the grammar
    pub const COMMANDS: [Symbol; 3] = [Symbol::Eval, Symbol::Check, Symbol::Help];

    /// its text
    pub fn text(self) -> &'static str {
        match self {
            Symbol::Colon => ":",
            Symbol::EqDef => ":=",
            Symbol::LParen => "(",
            Symbol::RParen => ")",
            Symbol::Minus => "-",
            Symbol::Eval => "#eval",
            Symbol::Check => "#check",
            Symbol::Help => "#help",
        }
    }

    /// the command named `name`, without the `#`
    pub fn command(name: &str) -> Option<Self> {
        Self::COMMANDS
            .into_iter()
            .find(|command| command.text()[1..] == *name)
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text())
    }
}
