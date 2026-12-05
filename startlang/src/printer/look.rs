//! The look of an IR: its annotations (`Themed`) written in the theme of the
//! printer, and `Look`, the printer of an IR that builds, lays out and writes
//! its documents.

use super::Printer;
use ir::printer::DocBuilder;
use ir::token::printer::Printer as IrPrinter;
use ir::{kir, lir, pir, sir, tir};
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// Themed
// ============================================================================

/// what has a look in a theme of the printer: the annotations of an IR
pub trait Themed: Copy + 'static {
    /// write `text` in the look `self` has in the theme of its IR
    fn write(&self, printer: &Printer, text: &str, out: &mut impl fmt::Write) -> fmt::Result;
}

macro_rules! themed {
    ($($ann:ty => $theme:ident),* $(,)?) => {$(
        impl Themed for $ann {
            fn write(&self, printer: &Printer, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
                printer.$theme.write(self, text, out)
            }
        }
    )*};
}

themed! {
    ir::token::printer::Ann => token_theme,
    pir::printer::Ann => pir_theme,
    sir::printer::Ann => sir_theme,
    kir::printer::Ann => kir_theme,
    tir::printer::Ann => tir_theme,
    lir::printer::Ann => lir_theme,
}

// ============================================================================
// Look
// ============================================================================

/// the printer, for the IR of the annotations `Annot`: it builds its documents,
/// says how it wants the numbers written, lays them out at its width and
/// writes them in the look of the theme of the IR
pub struct Look<'p, Annot> {
    printer: &'p Printer,
    annot: PhantomData<fn(Annot)>,
}

impl<'p, Annot> Look<'p, Annot> {
    pub(crate) fn new(printer: &'p Printer) -> Look<'p, Annot> {
        Look {
            printer,
            annot: PhantomData,
        }
    }
}

impl<Annot> DocBuilder for Look<'_, Annot>
where
    Annot: Themed,
{
    type Annot = Annot;

    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        self.printer.grouping
    }

    fn positive_exponent(&self) -> usize {
        self.printer.positive_exponent
    }

    fn negative_exponent(&self) -> usize {
        self.printer.negative_exponent
    }
}

impl<Annot> IrPrinter for Look<'_, Annot>
where
    Annot: Themed,
{
    fn width(&self) -> usize {
        self.printer.width
    }

    fn write(&self, ann: &Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        ann.write(self.printer, text, out)
    }
}
