//! What every compilation pass is: an IR in, an IR out, made by its builder.

use crate::CheckedResult;

/// a compilation pass: `Input` → `Output`; made by its builder, then run:
/// `Parser::builder().debug(true).build().run(&tokens)`
pub trait Pass: Sized {
    /// sets the parameters of the pass one by one, then builds it
    type Builder: Builder<Pass = Self>;
    /// the IR it reads (`TokenStream` for the parser, `Checked<pir::File>`, …),
    /// borrowed for `'i`
    type Input<'i>: ?Sized;
    /// the IR it makes; it can borrow the pass for `'o` (the resolver gives
    /// its module, kept in its program)
    type Output<'o>
    where
        Self: 'o;

    /// its builder: the default parameters, an empty state
    fn builder() -> Self::Builder {
        Self::Builder::default()
    }

    /// run the pass on `input`: what it could make, and every error
    fn run<'o>(&'o mut self, input: &Self::Input<'_>) -> CheckedResult<Self::Output<'o>>;
}

/// builds a pass, one setter per parameter
pub trait Builder: Default {
    type Pass: Pass;

    /// the pass, with the parameters set
    fn build(self) -> Self::Pass;
}
