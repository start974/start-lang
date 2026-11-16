//! Printing shared by every IR: a node builds a document annotated with what
//! each piece is (`Pretty`), a `Printer` lays it out and writes each
//! annotated piece with its look. Each IR has its own annotations.

use pretty::{RcDoc, Render, RenderAnnotated};
use std::fmt;

/// builds the annotated document of a part of an IR
pub trait Pretty {
    /// the annotations of the IR: small tags, copied by the printer while it
    /// writes them
    type Ann: Copy;

    fn pretty(&self) -> RcDoc<'_, Self::Ann>;
}

/// renders a document of annotations `A`: laid out at its width, each
/// annotated piece written with its look
pub trait Printer<A>: Sized
where
    A: Copy,
{
    /// the width the document is laid out at
    fn width(&self) -> usize;

    /// write `text` with the look of `ann`
    fn write(&self, ann: &A, text: &str, out: &mut impl fmt::Write) -> fmt::Result;

    /// write `doc` to `out`
    fn render(&self, doc: &RcDoc<'_, A>, out: &mut impl fmt::Write) -> fmt::Result {
        doc.render_raw(
            self.width(),
            &mut Stream {
                printer: self,
                out,
                anns: Vec::new(),
            },
        )
    }

    /// `x` rendered, for `format!`, `println!`, …: written to their formatter
    fn display<'p, P>(&'p self, x: &'p P) -> Display<'p, Self, P>
    where
        P: Pretty<Ann = A>,
    {
        Display { printer: self, x }
    }

    /// the text of `x`
    fn to_string<P>(&self, x: &P) -> String
    where
        P: Pretty<Ann = A>,
    {
        self.display(x).to_string()
    }

    /// `x` on stdout, then a newline
    fn println<P>(&self, x: &P)
    where
        P: Pretty<Ann = A>,
    {
        println!("{}", self.display(x));
    }

    /// `x` on stderr, then a newline
    fn eprintln<P>(&self, x: &P)
    where
        P: Pretty<Ann = A>,
    {
        eprintln!("{}", self.display(x));
    }
}

/// no look, at a width of 80: each piece written as is, whatever its
/// annotation
pub struct Plain;

impl<A> Printer<A> for Plain
where
    A: Copy,
{
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &A, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

/// a printer borrowed prints as the printer
impl<A, T> Printer<A> for &T
where
    T: Printer<A>,
    A: Copy,
{
    fn width(&self) -> usize {
        (*self).width()
    }

    fn write(&self, ann: &A, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        (*self).write(ann, text, out)
    }
}

/// an item of an IR: its documentation on the line before, if it has one,
/// then its keyword and its content
pub fn item<'a, A>(
    doc: Option<RcDoc<'a, A>>,
    keyword: RcDoc<'a, A>,
    content: RcDoc<'a, A>,
) -> RcDoc<'a, A> {
    let line = keyword.append(RcDoc::space()).append(content).group();
    match doc {
        Some(doc) => doc.append(RcDoc::hardline()).append(line),
        None => line,
    }
}

/// a section of a module: its title `(* --- title --- *)` annotated by `ann`,
/// then its items, one per line; its title alone when it has none
pub fn section<'a, A, I>(title: &str, ann: A, items: I) -> RcDoc<'a, A>
where
    I: IntoIterator<Item = RcDoc<'a, A>>,
{
    let title = RcDoc::text(format!("(* --- {title} --- *)")).annotate(ann);
    items.into_iter().fold(title, |doc, item| {
        doc.append(RcDoc::hardline()).append(item)
    })
}

/// `x` rendered by `printer` (`Printer::display`)
pub struct Display<'p, T, P> {
    printer: &'p T,
    x: &'p P,
}

impl<T, P> fmt::Display for Display<'_, T, P>
where
    T: Printer<P::Ann>,
    P: Pretty,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.printer.render(&self.x.pretty(), f)
    }
}

/// `out` as the `pretty` crate writes to it: a piece is written by the
/// printer with its innermost annotation, as is without one
struct Stream<'p, T, A, W> {
    printer: &'p T,
    out: &'p mut W,
    /// the annotations open, the innermost last
    anns: Vec<A>,
}

impl<T, A, W> Render for Stream<'_, T, A, W>
where
    T: Printer<A>,
    A: Copy,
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

impl<T, A, W> RenderAnnotated<'_, A> for Stream<'_, T, A, W>
where
    T: Printer<A>,
    A: Copy,
    W: fmt::Write,
{
    fn push_annotation(&mut self, ann: &A) -> Result<(), Self::Error> {
        self.anns.push(*ann);
        Ok(())
    }

    fn pop_annotation(&mut self) -> Result<(), Self::Error> {
        self.anns.pop().map(|_| ()).ok_or(fmt::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// annotations of a test IR
    #[derive(Clone, Copy)]
    enum Ann {
        Keyword,
        Name,
    }

    /// writes each piece as `[ann|text]`, at its width
    struct Brackets(usize);

    impl Printer<Ann> for Brackets {
        fn width(&self) -> usize {
            self.0
        }

        fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
            let ann = match ann {
                Ann::Keyword => "kw",
                Ann::Name => "name",
            };
            write!(out, "[{ann}|{text}]")
        }
    }

    /// `Eval x`, `x` a name in the keyword
    struct Eval;

    impl Pretty for Eval {
        type Ann = Ann;

        fn pretty(&self) -> RcDoc<'_, Ann> {
            RcDoc::text("Eval")
                .append(RcDoc::text(" "))
                .append(RcDoc::text("x").annotate(Ann::Name))
                .annotate(Ann::Keyword)
                .append(RcDoc::text("."))
        }
    }

    fn printer(width: usize) -> Brackets {
        Brackets(width)
    }

    #[test]
    fn pieces_written_by_the_theme() {
        assert_eq!(printer(80).to_string(&Eval), "[kw|Eval][kw| ][name|x].");
    }

    /// `doc`, `keyword` and `content` as an item, printed
    fn printed_item(
        doc: Option<&'static str>,
        keyword: &'static str,
        content: &'static str,
    ) -> String {
        let doc = item(
            doc.map(|doc| RcDoc::text(doc).annotate(Ann::Name)),
            RcDoc::text(keyword).annotate(Ann::Keyword),
            RcDoc::text(content),
        );
        let mut out = String::new();
        printer(80).render(&doc, &mut out).unwrap();
        out
    }

    #[test]
    fn an_item_with_its_documentation_before() {
        assert_eq!(printed_item(None, "eval", "a"), "[kw|eval] a");
        assert_eq!(
            printed_item(Some("(** d *)"), "def", "a := 1"),
            "[name|(** d *)]\n[kw|def] a := 1"
        );
    }

    #[test]
    fn a_section_its_title_then_its_items() {
        let printed = |items: Vec<&'static str>| {
            let doc = section("t", Ann::Keyword, items.into_iter().map(RcDoc::text));
            let mut out = String::new();
            printer(80).render(&doc, &mut out).unwrap();
            out
        };
        assert_eq!(printed(vec!["a", "b"]), "[kw|(* --- t --- *)]\na\nb");
        assert_eq!(printed(vec![]), "[kw|(* --- t --- *)]");
    }

    #[test]
    fn laid_out_at_the_width() {
        let doc: RcDoc<'_, Ann> = RcDoc::text("a")
            .append(RcDoc::line())
            .append(RcDoc::text("b"))
            .group();
        let printed = |width| {
            let mut out = String::new();
            printer(width).render(&doc, &mut out).unwrap();
            out
        };
        assert_eq!(printed(80), "a b");
        assert_eq!(printed(2), "a\nb");
    }
}
