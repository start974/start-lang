//! `Display`: a node rendered by a printer, for `format!` and `println!`.

use super::{Pretty, Printer};
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// Display
// ============================================================================

/// `x` rendered by `printer` (`Printer::display`)
pub struct Display<'p, T, P, Aux = ()> {
    pub(super) printer: &'p T,
    pub(super) x: &'p P,
    pub(super) aux: PhantomData<fn(Aux)>,
}

impl<T, P, Aux> fmt::Display for Display<'_, T, P, Aux>
where
    T: Printer<Aux>,
    P: Pretty<T, Aux>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.printer.render(&self.x.pretty(self.printer), f)
    }
}
