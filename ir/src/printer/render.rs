//! The `Printer`: it lays out a document and writes each annotated piece with
//! its look.

use super::stream::Stream;
use super::{DocBuilder, Pretty, WithAux};
use pretty::RcDoc;
use std::fmt;
use std::marker::PhantomData;

/// renders a document of the annotations of its builder: laid out at its
/// width, each annotated piece written with its look. `Aux` is what its
/// builder carries (`DocBuilder::with_aux`), the names of the program for a
/// node that shows a use by its name
pub trait Printer<Aux = ()>: DocBuilder<Aux> + Sized {
    /// the width the document is laid out at
    fn width(&self) -> usize;

    /// write `text` with the look of `ann`
    fn write(&self, ann: &Self::Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result;

    /// write `doc` to `out`
    fn render(&self, doc: &RcDoc<'_, Self::Annot>, out: &mut impl fmt::Write) -> fmt::Result {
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

/// a printer borrowed builds and prints as the printer
impl<T, Aux> DocBuilder<Aux> for &T
where
    T: DocBuilder<Aux>,
{
    type Annot = T::Annot;

    fn aux(&self) -> &Aux {
        (*self).aux()
    }

    fn grouping(&self) -> usize {
        (*self).grouping()
    }

    fn positive_exponent(&self) -> usize {
        (*self).positive_exponent()
    }

    fn negative_exponent(&self) -> usize {
        (*self).negative_exponent()
    }
}

impl<T, Aux> Printer<Aux> for &T
where
    T: Printer<Aux>,
{
    fn width(&self) -> usize {
        (*self).width()
    }

    fn write(&self, ann: &Self::Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        (*self).write(ann, text, out)
    }
}

/// a printer that carries `aux` prints as the printer
impl<B, V> Printer<V> for WithAux<B, V>
where
    B: Printer,
{
    fn width(&self) -> usize {
        self.builder.width()
    }

    fn write(&self, ann: &Self::Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.builder.write(ann, text, out)
    }
}

/// `x` rendered by `printer` (`Printer::display`)
pub struct Display<'p, T, P, Aux = ()> {
    printer: &'p T,
    x: &'p P,
    aux: PhantomData<fn(Aux)>,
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
