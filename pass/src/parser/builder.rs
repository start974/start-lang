//! Builder of a `Parser`.

use ir::location::SourceId;

/// builds a `Parser`: `Parser::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Parser,
}

impl Builder {
    /// source of the tokens, kept in the `pir::File`
    pub fn source(mut self, source: SourceId) -> Self {
        self.pass.source = source;
        self
    }

    /// print the `pir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Parser;

    fn build(self) -> super::Parser {
        self.pass
    }
}
