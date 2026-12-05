//! `Plain`: the printer without look, for the tests and the debug output.

use super::{Annotation, DocBuilder, Printer};
use std::fmt;

// ============================================================================
// Plain
// ============================================================================

/// no look, at a width of 80: each piece written as is, whatever its
/// annotation
#[derive(Debug, Clone, Copy, Default)]
pub struct Plain;

/// the `Plain` printer
pub const PLAIN: Plain = Plain;

impl Plain {
    pub const fn new() -> Plain {
        Plain
    }
}

impl Printer for Plain {
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

/// `Plain` builds its documents as Rust writes the numbers: no groups,
/// `9900000000000000.0` but `1.0e16`, `0.0001` but `9.0e-5`
impl DocBuilder for Plain {
    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        0
    }

    fn positive_exponent(&self) -> usize {
        16
    }

    fn negative_exponent(&self) -> usize {
        3
    }
}
