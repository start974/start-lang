//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

mod debug;
mod errors;
mod look;
mod strings;
pub mod theme;

use diagnostic::printer::Sources;

pub use look::{Look, Themed};

// ============================================================================
// Printer
// ============================================================================

/// what prints on a terminal: the look of each IR, and the exit code so far
pub struct Printer {
    /// the width the IRs are laid out at
    width: usize,
    /// the digits of the numbers by groups of this size
    grouping: usize,
    /// the most digits before the point of a floating-point number written in
    /// full, the most zeros after it
    positive_exponent: usize,
    negative_exponent: usize,
    /// look of the tokens
    token_theme: theme::token::Theme,
    /// look of `pir`
    pir_theme: theme::pir::Theme,
    /// look of `sir`
    sir_theme: theme::sir::Theme,
    /// look of `kir`
    kir_theme: theme::kir::Theme,
    /// look of `tir`
    tir_theme: theme::tir::Theme,
    /// look of `lir`
    lir_theme: theme::lir::Theme,
    /// look of the errors
    error_theme: theme::error::Theme,
    /// exit code so far: the code of the only error, `1` for several
    code: i32,
    /// the sources of the errors
    sources: Sources,
}

impl Default for Printer {
    fn default() -> Self {
        Self::new()
    }
}

impl Printer {
    pub fn new() -> Self {
        Self {
            width: 80,
            grouping: 3,
            // those of Rust: `9900000000000000.0` but `1.0e16`, `0.0001` but
            // `9.0e-5`
            positive_exponent: 16,
            negative_exponent: 3,
            token_theme: theme::token::Theme::colored(),
            pir_theme: theme::pir::Theme::colored(),
            sir_theme: theme::sir::Theme::colored(),
            kir_theme: theme::kir::Theme::colored(),
            tir_theme: theme::tir::Theme::colored(),
            lir_theme: theme::lir::Theme::colored(),
            error_theme: theme::error::Theme::colored(),
            code: 0,
            sources: Sources::default(),
        }
    }

    /// the printer for the IR of the annotations `A`
    pub fn look<A>(&self) -> Look<'_, A>
    where
        A: Themed,
    {
        Look::new(self)
    }

    /// exit code so far
    pub fn code(&self) -> i32 {
        self.code
    }

    /// the exit code of a program that ran without error: its own
    pub fn exit_with(&mut self, code: u8) {
        self.code = code.into();
    }
}
