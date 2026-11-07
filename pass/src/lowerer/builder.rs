//! Builder of a `Lowerer`.

/// builds a `Lowerer`: `Lowerer::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone, Copy)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Lowerer,
}

impl Builder {
    /// print the `sir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Lowerer;

    fn build(self) -> super::Lowerer {
        self.pass
    }
}
