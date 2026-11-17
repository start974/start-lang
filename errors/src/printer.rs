//! Printing of the errors: each piece of a message
//! annotated with the part of the error it is in and whether it is
//! important (`Ann`); an `ErrorPrinter` gives each annotation its look, and
//! the label under the code its color.

use crate::message::MessageKind;
use crate::{Diagnostic, Message};
use ariadne::{Cache, Color, Config, Fmt as _, IndexType, Label, ReportKind};
use location::{SourceId, Span};
use std::fmt::{self, Write as _};

/// the part of an error a message is in
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// the header: `Type mismatch.`
    Head,
    /// the text, on the label under the code
    Text,
    /// the expected, found, recovery and help
    Note,
}

/// what a piece of a message is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ann {
    pub part: Part,
    /// `Message::important`: a name, a type, a token
    pub important: bool,
}

/// writes the errors: the look of each piece of their messages, and the
/// color of their label
pub trait ErrorPrinter {
    /// write `text` with the look of `ann`
    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result;

    /// the color of the label under the code; `None`: no color at all
    fn label(&self) -> Option<ariadne::Color>;

    /// the text of `msg`, in `part`
    fn message(&self, msg: &Message, part: Part) -> String {
        let ann = |important| Ann { part, important };
        let mut text = String::new();
        for kind in &msg.0 {
            match kind {
                MessageKind::Normal(piece) => self.write(&ann(false), piece, &mut text),
                MessageKind::Important(piece) => self.write(&ann(true), piece, &mut text),
                MessageKind::NewLine => text.write_char('\n'),
            }
            .expect("writing to a string does not fail");
        }
        text
    }

    /// the text of `err`, any `Diagnostic`, with its place in the source
    /// `id`, read in `cache`
    fn render_error<D>(&self, err: &D, id: &SourceId, cache: impl Cache<SourceId>) -> String
    where
        D: Diagnostic + ?Sized,
    {
        let mut text = Vec::new();
        report(self, err, id)
            .write(cache, &mut text)
            .expect("writing to memory does not fail");
        let mut text = String::from_utf8(text).expect("ariadne writes UTF-8");
        // without a text, no label: ariadne writes the header only
        if err.text().is_nil() {
            if let Some(note) = note(self, err) {
                text.push_str(&format!("Note: {note}\n"));
            }
            let help = err.help();
            if !help.is_nil() {
                text.push_str(&format!("Help: {}\n", self.message(&help, Part::Note)));
            }
        }
        text
    }

    /// `err`, any `Diagnostic`, on stderr, with its place in the source `id`
    fn eprint<D>(&self, err: &D, id: &SourceId, cache: &mut impl Cache<SourceId>)
    where
        D: Diagnostic + ?Sized,
    {
        eprint!("{}", self.render_error(err, id, cache));
    }
}

/// no look: each piece written as is, without color
pub struct Plain;

impl ErrorPrinter for Plain {
    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }

    fn label(&self) -> Option<ariadne::Color> {
        None
    }
}

/// a printer borrowed prints as the printer
impl<T> ErrorPrinter for &T
where
    T: ErrorPrinter,
{
    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        (*self).write(ann, text, out)
    }

    fn label(&self) -> Option<ariadne::Color> {
        (*self).label()
    }
}

/// a place in a source, as `ariadne` reads it
#[derive(Debug, Clone, Copy)]
struct Location<'a> {
    id: &'a SourceId,
    span: Span,
}

impl ariadne::Span for Location<'_> {
    type SourceId = SourceId;

    // a `u32` always fits in a `usize` on the targets of the tools
    fn start(&self) -> usize {
        self.span.start() as usize
    }

    fn end(&self) -> usize {
        self.span.end() as usize
    }

    fn source(&self) -> &SourceId {
        self.id
    }
}

/// a report of `ariadne`, on a place in a source
type Report<'a> = ariadne::Report<'a, Location<'a>>;

/// the report of `err` in the source `id`; ariadne only names `Note` and
/// `Help`: the expected, found and recovery are in its note
fn report<'a, T, D>(printer: &T, err: &D, id: &'a SourceId) -> Report<'a>
where
    T: ErrorPrinter + ?Sized,
    D: Diagnostic + ?Sized,
{
    // without it, `auto-color` colors the frame of `Plain` in a terminal
    let config = Config::default()
        .with_index_type(IndexType::Byte)
        .with_color(printer.label().is_some());
    let loc = Location {
        id,
        span: err.span(),
    };
    let mut report_builder = Report::build(ReportKind::Error, loc)
        .with_config(config)
        .with_code(err.code())
        .with_message(printer.message(&err.title(), Part::Head));
    let text = err.text();
    if !text.is_nil() {
        let mut label = Label::new(loc).with_message(printer.message(&text, Part::Text));
        if let Some(color) = printer.label() {
            label = label.with_color(color);
        }
        report_builder.add_label(label)
    }
    // one note, so that ariadne does not number it
    if let Some(note) = note(printer, err) {
        report_builder.add_note(note);
    }
    let help = err.help();
    if !help.is_nil() {
        report_builder.add_help(printer.message(&help, Part::Note));
    }
    report_builder.finish()
}

/// the color ariadne gives `Note` and `Help` (`Config::note_color`, private)
const NOTE_COLOR: Color = Color::Fixed(115);

/// the expected, found and recovery of `err`, one per line, their names
/// aligned, of the color of `Note` when the printer colors
fn note<T, D>(printer: &T, err: &D) -> Option<String>
where
    T: ErrorPrinter + ?Sized,
    D: Diagnostic + ?Sized,
{
    let named: Vec<_> = [
        ("Expected", err.expected()),
        ("Found", err.found()),
        ("Recovery", err.recovery()),
    ]
    .into_iter()
    .filter(|(_, msg)| !msg.is_nil())
    .collect();
    let width = named.iter().map(|(name, _)| name.len()).max()? + 2;
    let colored = printer.label().is_some();
    let lines: Vec<String> = named
        .iter()
        .flat_map(|(name, msg)| {
            let text = printer.message(msg, Part::Note);
            // the padding after the `:`, both outside the color, as `Note:`
            let pad = " ".repeat(width - name.len() - 1);
            let name = match colored {
                true => format!("{}:", name.fg(NOTE_COLOR)),
                false => format!("{name}:"),
            };
            text.lines()
                .enumerate()
                .map(|(i, line)| match i {
                    0 => format!("{name}{pad}{line}"),
                    _ => format!("{:width$}{line}", ""),
                })
                .collect::<Vec<_>>()
        })
        .collect();
    // `Note:` alone on its line, the named messages under it
    Some(format!("\n{}", lines.join("\n")))
}

#[cfg(test)]
#[allow(deprecated)] // the tests of an `Error`, a `Diagnostic` until it is removed
mod tests {
    use super::*;
    use crate::Error;
    use location::Span;

    /// writes each piece as `[part|text]`, `!` when important
    struct Brackets;

    impl ErrorPrinter for Brackets {
        fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
            let mark = if ann.important { "!" } else { "" };
            write!(out, "[{:?}{mark}|{text}]", ann.part)
        }

        fn label(&self) -> Option<ariadne::Color> {
            None
        }
    }

    #[test]
    fn pieces_annotated_with_their_part() {
        let m = Message::text("Found ")
            .append(Message::text("nat").important())
            .with_text(".");
        assert_eq!(
            Brackets.message(&m, Part::Note),
            "[Note|Found ][Note!|nat][Note|.]"
        );
    }

    #[test]
    fn rendered_expected_found_recovery_aligned_in_the_note() {
        let error = Error::new(202, Message::text("Parsing error"))
            .with_span(Span::new(5, 6))
            .with_text(Message::text("unexpected token."))
            .with_expected(Message::text("\":\", \".\""))
            .with_found(Message::text("\"2\""))
            .with_recovery(Message::text("the command is skipped"))
            .with_help(Message::text("fix it"));
        let source = SourceId::Unknown;
        let cache = (source.clone(), ariadne::Source::from("Eval 2."));
        let rendered = Plain.render_error(&error, &source, cache);
        let tail: Vec<_> = rendered.lines().rev().take(5).collect();
        assert_eq!(
            tail,
            [
                "───╯",
                "   │       Recovery: the command is skipped",
                "   │       Found:    \"2\"",
                "   │       Expected: \":\", \".\"",
                "   │ Note: ",
            ],
            "{rendered}"
        );
        assert!(rendered.contains("Help: fix it"), "{rendered}");
    }

    #[test]
    fn without_a_place_the_help_after_the_header() {
        let error = Error::new(102, Message::text("Unknown file extension."))
            .with_help(Message::text("name it `.snbx`"));
        let source = SourceId::Unknown;
        let cache = (source.clone(), ariadne::Source::from(""));
        assert_eq!(
            Plain.render_error(&error, &source, cache),
            "[102] Error: Unknown file extension.\nHelp: name it `.snbx`\n"
        );
    }

    /// a diagnostic of its own, no `Error` in between
    struct Unclosed;

    impl location::Spanned for Unclosed {
        fn span(&self) -> Span {
            Span::new(6, 7)
        }
    }

    impl Diagnostic for Unclosed {
        fn code(&self) -> i32 {
            999
        }
        fn title(&self) -> Message {
            Message::text("Unclosed")
        }
        fn text(&self) -> Message {
            Message::text("not closed.")
        }
        fn expected(&self) -> Message {
            Message::text("\")\"")
        }
    }

    #[test]
    fn any_diagnostic_is_printed() {
        let source = SourceId::Unknown;
        let cache = (source.clone(), ariadne::Source::from("#eval (1"));
        let rendered = Plain.render_error(&Unclosed, &source, cache);
        assert!(rendered.starts_with("[999] Error: Unclosed"), "{rendered}");
        assert!(rendered.contains("not closed."), "{rendered}");
        assert!(rendered.contains("Expected: \")\""), "{rendered}");
        assert!(!rendered.contains("Found"), "{rendered}");
    }

    #[test]
    fn report_generation() {
        let error = Error::new(1002, Message::text("Another error"))
            .with_span(Span::new(10, 20))
            .with_text(Message::text("Detailed error description."));
        let report = report(&Plain, &error, &SourceId::Unknown);
        let dbg_str = format!("{report:?}");
        assert!(dbg_str.contains("Another error"));
        assert!(dbg_str.contains("1002"));
    }
}
