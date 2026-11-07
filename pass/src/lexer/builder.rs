//! Builder of a `Lexer`.

/// builds a `Lexer`: `Lexer::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone, Copy)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Lexer,
}

impl Builder {
    /// print the tokens
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Lexer;

    fn build(self) -> super::Lexer {
        self.pass
    }
}
