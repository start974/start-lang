//! `Plain`: the printer without look, for the tests and the debug output.

use super::{DocBuilder, Printer};
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// Plain
// ============================================================================

/// no look, at a width of 80: each piece written as is, whatever its
/// annotation. It prints the IR of the annotations `Annot`; each IR gives its
/// own (`sir::printer::Plain`)
pub struct Plain<Annot>(PhantomData<fn(Annot)>);

impl<Annot> Plain<Annot> {
    pub const fn new() -> Plain<Annot> {
        Plain(PhantomData)
    }
}

impl<Annot> Default for Plain<Annot> {
    fn default() -> Plain<Annot> {
        Plain::new()
    }
}

impl<Annot> Printer for Plain<Annot>
where
    Annot: Copy + 'static,
{
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

/// `Plain` builds its documents as Rust writes the numbers: no groups,
/// `9900000000000000.0` but `1.0e16`, `0.0001` but `9.0e-5`
impl<Annot> DocBuilder for Plain<Annot>
where
    Annot: Copy + 'static,
{
    type Annot = Annot;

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
