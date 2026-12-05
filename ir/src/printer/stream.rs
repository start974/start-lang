//! `Stream`: how a document is written by a `Printer`, piece by piece.

use super::{Annotation, Printer};
use pretty::{Render, RenderAnnotated};
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// Stream
// ============================================================================

/// `out` as the `pretty` crate writes to it: a piece is written by the
/// printer with its innermost annotation, as is without one
pub(super) struct Stream<'p, T, W, Aux = ()> {
    pub(super) printer: &'p T,
    pub(super) out: &'p mut W,
    /// the annotations open, the innermost last
    pub(super) anns: Vec<Annotation>,
    pub(super) aux: PhantomData<fn(Aux)>,
}

impl<T, W, Aux> Render for Stream<'_, T, W, Aux>
where
    T: Printer<Aux>,
    W: fmt::Write,
{
    type Error = fmt::Error;

    fn write_str(&mut self, s: &str) -> Result<usize, Self::Error> {
        self.write_str_all(s).map(|()| s.len())
    }

    fn write_str_all(&mut self, s: &str) -> Result<(), Self::Error> {
        match self.anns.last() {
            Some(ann) => self.printer.write(ann, s, self.out),
            None => self.out.write_str(s),
        }
    }

    fn fail_doc(&self) -> Self::Error {
        fmt::Error
    }
}

impl<T, W, Aux> RenderAnnotated<'_, Annotation> for Stream<'_, T, W, Aux>
where
    T: Printer<Aux>,
    W: fmt::Write,
{
    fn push_annotation(&mut self, ann: &Annotation) -> Result<(), Self::Error> {
        self.anns.push(*ann);
        Ok(())
    }

    fn pop_annotation(&mut self) -> Result<(), Self::Error> {
        self.anns.pop().map(|_| ()).ok_or(fmt::Error)
    }
}
