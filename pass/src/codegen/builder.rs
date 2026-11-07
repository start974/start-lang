//! Builder of a `Codegen`.

/// builds a `Codegen`: `Codegen::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Codegen,
}

impl Builder {
    /// print the `lir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Codegen;

    fn build(self) -> super::Codegen {
        self.pass
    }
}
