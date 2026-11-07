//! What every compilation pass is: an IR in, an IR out, set by its settings.

use crate::CheckedResult;

/// a compilation pass: `Input` → `Output`, set by its `Settings`, which it
/// keeps in its body
pub trait Pass: Sized {
    /// what the pass is set with, made by `Settings::builder()`
    type Settings: Settings;
    /// the IR it reads (`str` for the lexer, `Checked<pir::File>`, …)
    type Input: ?Sized;
    /// the IR it makes
    type Output;

    /// a pass with these settings, and an empty state
    fn new(settings: Self::Settings) -> Self;

    /// the settings it was made with
    fn settings(&self) -> &Self::Settings;

    /// run the pass on `input`: what it could make, and every error
    fn run(&mut self, input: &Self::Input) -> CheckedResult<Self::Output>;
}

/// the settings of a pass, made by their builder
pub trait Settings: Sized {
    type Builder: SettingsBuilder<Settings = Self>;

    fn builder() -> Self::Builder {
        Self::Builder::default()
    }
}

/// builds the `Settings` of a pass, one setter per setting
pub trait SettingsBuilder: Default {
    type Settings;

    fn build(self) -> Self::Settings;
}
