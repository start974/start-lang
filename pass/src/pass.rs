//! What every compilation pass is: an IR in, an IR out, made by its builder.

use crate::CheckedResult;

/// a compilation pass: `Input` → `Output`; made by its builder, then run:
/// `Lexer::builder().debug(true).build().run(text)`
pub trait Pass: Sized {
    /// sets the parameters of the pass one by one, then builds it
    type Builder: Builder<Pass = Self>;
    /// the IR it reads (`str` for the lexer, `Checked<pir::File>`, …)
    type Input: ?Sized;
    /// the IR it makes
    type Output;

    /// its builder: the default parameters, an empty state
    fn builder() -> Self::Builder {
        Self::Builder::default()
    }

    /// run the pass on `input`: what it could make, and every error
    fn run(&mut self, input: &Self::Input) -> CheckedResult<Self::Output>;
}

/// builds a pass, one setter per parameter
pub trait Builder: Default {
    type Pass: Pass;

    /// the pass, with the parameters set
    fn build(self) -> Self::Pass;
}
