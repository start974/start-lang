//! Builder of a `Typer`.

/// builds a `Typer`: `Typer::builder()`, the setters, then `build`
#[derive(Debug, Default, Clone)]
pub struct Builder {
    /// the pass being set, with an empty state
    pass: super::Typer,
}

impl Builder {
    /// print the `tir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl crate::Builder for Builder {
    type Pass = super::Typer;

    fn build(self) -> super::Typer {
        self.pass
    }
}
