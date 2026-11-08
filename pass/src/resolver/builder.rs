//! Builder of a `Resolver`.

use super::Resolver;
use super::ordered::Ordered;
use super::scope::Scope;
use super::{Declare, Resolve};
use ir::kir;

/// builds a `Resolver` of the mode `M`: `Resolver::<M>::builder()`, the
/// setters, then `build`
#[derive(Debug, Default, Clone)]
pub struct Builder<M = Ordered> {
    /// the pass being set, with an empty state
    pass: Resolver<M>,
}

impl<M> Builder<M> {
    /// the modules resolved before (none by default): the new file imports
    /// them, its names in scope after theirs
    pub fn program(mut self, program: kir::Program) -> Self {
        self.pass.scope = Scope::of(&program);
        self.pass.program = program;
        self
    }

    /// print the `kir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.pass.debug = debug;
        self
    }
}

impl<M> crate::Builder for Builder<M>
where
    M: Declare + Resolve + 'static,
{
    type Pass = Resolver<M>;

    fn build(self) -> Resolver<M> {
        self.pass
    }
}
