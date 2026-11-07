//! Builder of a `Resolver`.

/// builds a `Resolver`: `Resolver::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Resolver,
}

impl Builder {
    /// print the `kir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Resolver;

    fn build(self) -> super::Resolver {
        self.pass
    }
}
