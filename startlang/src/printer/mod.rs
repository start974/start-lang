//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

mod debug;
mod errors;
pub mod theme;

use diagnostic::printer::Sources;
use ir::printer::{Annotation, DocBuilder, Printer as IrPrinter};
use std::fmt;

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
    /// look of the IRs
    theme_ir: theme::ir::Theme,
    /// look of the errors
    theme_error: theme::error::Theme,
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
            theme_ir: theme::ir::Theme::colored(),
            theme_error: theme::error::Theme::colored(),
            code: 0,
            sources: Sources::default(),
        }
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

// ============================================================================
// Look
// ============================================================================

impl DocBuilder for Printer {
    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        self.grouping
    }

    fn positive_exponent(&self) -> usize {
        self.positive_exponent
    }

    fn negative_exponent(&self) -> usize {
        self.negative_exponent
    }
}

impl IrPrinter for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.theme_ir.write(ann, text, out)
    }
}
