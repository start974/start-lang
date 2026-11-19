//! `Printer`, `Pretty`, `item`, `section`: shared by every IR

use ir::printer::{Pretty, Printer, item, section};
use pretty::RcDoc;
use std::fmt;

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
    assert_eq!(printer(80).string_of(&Eval), "[kw|Eval][kw| ][name|x].");
}

/// `doc`, `keyword` and `content` as an item, printed
fn printed_item(doc: Option<&'static str>, keyword: &'static str, content: &'static str) -> String {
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

#[test]
fn a_printer_borrowed_prints_as_the_printer() {
    /// `Eval` printed by any printer, taken by value
    fn printed<P>(printer: P) -> String
    where
        P: Printer<Ann>,
    {
        printer.string_of(&Eval)
    }

    let printer = printer(80);
    assert_eq!(printed(&printer), printer.string_of(&Eval));
    assert_eq!(
        format!("{}", printer.display(&Eval)),
        "[kw|Eval][kw| ][name|x]."
    );
    // on stdout and stderr: only that they write
    printer.println(&Eval);
    printer.eprintln(&Eval);
}
