//! The symbols: what is written in quotes and could not be a name.

// ============================================================================
// Symbol
// ============================================================================

/// what is written in quotes and could not be a name: `:=`, `:`, `(`, `)`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Colon,
    EqDef,
    LParen,
    RParen,
}

impl Symbol {
    /// its text
    pub fn text(self) -> &'static str {
        match self {
            Symbol::Colon => ":",
            Symbol::EqDef => ":=",
            Symbol::LParen => "(",
            Symbol::RParen => ")",
        }
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text())
    }
}
