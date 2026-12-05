//! The `Printer`: it lays out a document and writes each annotated piece with
//! its look.

use super::Annotation;
use super::display::Display;
use super::stream::Stream;
use super::{DocBuilder, Pretty, WithAux};
use pretty::RcDoc;
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// Printer
// ============================================================================

/// renders a document of the annotations of its builder: laid out at its
/// width, each annotated piece written with its look. `Aux` is what its
/// builder carries (`DocBuilder::with_aux`), the names of the program for a
/// node that shows a use by its name
pub trait Printer<Aux = ()>: DocBuilder<Aux> + Sized {
    /// the width the document is laid out at
    fn width(&self) -> usize;

    /// write `text` with the look of `ann`
    fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result;

    /// write `doc` to `out`
    fn render(&self, doc: &RcDoc<'_, Annotation>, out: &mut impl fmt::Write) -> fmt::Result {
        doc.render_raw(
            self.width(),
            &mut Stream {
                printer: self,
                out,
                anns: Vec::new(),
                aux: PhantomData,
            },
        )
    }

    /// `x` rendered, for `format!`, `println!`, …: written to their formatter
    fn display<'p, P>(&'p self, x: &'p P) -> Display<'p, Self, P, Aux>
    where
        P: Pretty<Self, Aux>,
    {
        Display {
            printer: self,
            x,
            aux: PhantomData,
        }
    }

    /// the text of `x`
    fn string_of<P>(&self, x: &P) -> String
    where
        P: Pretty<Self, Aux>,
    {
        self.display(x).to_string()
    }

    /// `x` on stdout, then a newline
    fn println<P>(&self, x: &P)
    where
        P: Pretty<Self, Aux>,
    {
        println!("{}", self.display(x));
    }

    /// `x` on stderr, then a newline
    fn eprintln<P>(&self, x: &P)
    where
        P: Pretty<Self, Aux>,
    {
        eprintln!("{}", self.display(x));
    }
}

// ============================================================================
// Borrowed
// ============================================================================

/// a printer borrowed prints as the printer
impl<T, Aux> Printer<Aux> for &T
where
    T: Printer<Aux>,
{
    fn width(&self) -> usize {
        (*self).width()
    }

    fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        (*self).write(ann, text, out)
    }
}

// ============================================================================
// Carrying names
// ============================================================================

/// a printer that carries `aux` prints as the printer
impl<B, V> Printer<V> for WithAux<B, V>
where
    B: Printer,
{
    fn width(&self) -> usize {
        self.builder.width()
    }

    fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.builder.write(ann, text, out)
    }
}
