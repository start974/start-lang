//! Printing of the errors: each piece of a message
//! annotated with the part of the error it is in and whether it is
//! important (`Ann`); an `ErrorPrinter` gives each annotation its look, and
//! the label under the code its color.

use crate::message::MessageKind;
use crate::{Diagnostic, Message};
use ariadne::{Cache, Color, Config, Fmt as _, IndexType, Label, ReportKind, Source};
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

    /// the color of the label under the code
    fn label(&self) -> ariadne::Color;

    /// whether the report is colored: its frame, `Note:`, its label
    fn colored(&self) -> bool;

    /// the bullet of an item at each depth, again from the first after the
    /// last
    fn bullets(&self) -> &[char];

    /// the sources of the errors, as ariadne reads them
    fn cache(&self) -> impl Cache<SourceId> + '_;

    /// add the source `id`, of text `content`, to the cache
    fn add_source(&mut self, id: SourceId, content: &str);

    /// the text of `msg`, in `part`
    fn message(&self, msg: &Message, part: Part) -> String {
        let mut text = String::new();
        write_message(self, msg, part, 0, &mut text).expect("writing to a string does not fail");
        text
    }

    /// the text of `err`, any `Diagnostic`, with its place in the source
    /// `id`, read in the cache
    fn render<D>(&self, err: &D, id: &SourceId) -> String
    where
        D: Diagnostic + ?Sized,
    {
        let mut text = Vec::new();
        report(self, err, id)
            .write(self.cache(), &mut text)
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
    fn eprint<D>(&self, err: &D, id: &SourceId)
    where
        D: Diagnostic + ?Sized,
    {
        eprint!("{}", self.render(err, id));
    }
}

/// the sources of the errors, by id, as ariadne reads them
#[derive(Debug, Clone, Default)]
pub struct Sources(Vec<(SourceId, Source<String>)>);

impl Sources {
    /// add the source `id`, of text `content`: replaces the one of the same
    /// id
    pub fn add(&mut self, id: SourceId, content: &str) {
        self.0.retain(|(other, _)| *other != id);
        self.0.push((id, Source::from(content.to_string())));
    }
}

impl Cache<SourceId> for &Sources {
    type Storage = String;

    fn fetch(&mut self, id: &SourceId) -> Result<&Source<String>, impl fmt::Debug> {
        (self.0.iter())
            .find(|(other, _)| other == id)
            .map(|(_, source)| source)
            .ok_or_else(|| format!("no source {id}"))
    }

    fn display<'a>(&self, id: &'a SourceId) -> Option<impl fmt::Display + 'a> {
        Some(id)
    }
}

/// no look: each piece written as is, without color
#[derive(Debug, Clone, Default)]
pub struct Plain {
    sources: Sources,
}

impl ErrorPrinter for Plain {
    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }

    fn label(&self) -> ariadne::Color {
        Color::Primary
    }

    fn colored(&self) -> bool {
        false
    }

    fn bullets(&self) -> &[char] {
        &['-', '*', '+']
    }

    fn cache(&self) -> impl Cache<SourceId> + '_ {
        &self.sources
    }

    fn add_source(&mut self, id: SourceId, content: &str) {
        self.sources.add(id, content);
    }
}

/// `msg`, in `part`, its items at `depth` (two spaces more each level)
fn write_message<T>(
    printer: &T,
    msg: &Message,
    part: Part,
    depth: usize,
    out: &mut String,
) -> fmt::Result
where
    T: ErrorPrinter + ?Sized,
{
    let ann = |important| Ann { part, important };
    for kind in &msg.0 {
        match kind {
            MessageKind::Normal(piece) => printer.write(&ann(false), piece, out)?,
            MessageKind::Important(piece) => printer.write(&ann(true), piece, out)?,
            MessageKind::NewLine => out.write_char('\n')?,
            MessageKind::Item { text, nested } => {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.write_char('\n')?;
                }
                let bullets = printer.bullets();
                let bullet = bullets[depth % bullets.len()];
                write!(out, "{:indent$}{bullet} ", "", indent = 2 * depth)?;
                write_message(printer, text, part, depth + 1, out)?;
                write_message(printer, nested, part, depth + 1, out)?;
            }
        }
    }
    Ok(())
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
        .with_color(printer.colored());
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
        if printer.colored() {
            label = label.with_color(printer.label());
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
    let colored = printer.colored();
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
            // a list goes under its name, from the next line
            let list = msg.starts_with_item();
            let lines = text.lines().enumerate().map(|(i, line)| match i {
                0 if !list => format!("{name}{pad}{line}"),
                _ => format!("{:width$}{line}", ""),
            });
            list.then(|| name.clone())
                .into_iter()
                .chain(lines)
                .collect::<Vec<_>>()
        })
        .collect();
    // `Note:` alone on its line, the named messages under it
    Some(format!("\n{}", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use location::Span;

    /// a diagnostic of the parts a test gives, nothing for the others
    struct Parts {
        code: i32,
        title: Message,
        span: Span,
        text: Message,
        expected: Message,
        found: Message,
        recovery: Message,
        help: Message,
    }

    impl Parts {
        /// `code` and `title` only, at no place
        fn new(code: i32, title: &str) -> Self {
            Parts {
                code,
                title: Message::text(title),
                span: Span::default(),
                text: Message::nil(),
                expected: Message::nil(),
                found: Message::nil(),
                recovery: Message::nil(),
                help: Message::nil(),
            }
        }
    }

    impl location::Spanned for Parts {
        fn span(&self) -> Span {
            self.span
        }
    }

    impl Diagnostic for Parts {
        fn code(&self) -> i32 {
            self.code
        }
        fn title(&self) -> Message {
            self.title.clone()
        }
        fn text(&self) -> Message {
            self.text.clone()
        }
        fn expected(&self) -> Message {
            self.expected.clone()
        }
        fn found(&self) -> Message {
            self.found.clone()
        }
        fn recovery(&self) -> Message {
            self.recovery.clone()
        }
        fn help(&self) -> Message {
            self.help.clone()
        }
    }

    /// writes each piece as `[part|text]`, `!` when important
    #[derive(Default)]
    struct Brackets(Sources);

    impl ErrorPrinter for Brackets {
        fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
            let mark = if ann.important { "!" } else { "" };
            write!(out, "[{:?}{mark}|{text}]", ann.part)
        }

        fn label(&self) -> ariadne::Color {
            Color::Primary
        }

        fn colored(&self) -> bool {
            false
        }

        fn bullets(&self) -> &[char] {
            &['-']
        }

        fn cache(&self) -> impl Cache<SourceId> + '_ {
            &self.0
        }

        fn add_source(&mut self, id: SourceId, content: &str) {
            self.0.add(id, content);
        }
    }

    #[test]
    fn pieces_annotated_with_their_part() {
        let m = Message::text("Found ")
            .append(Message::text("nat").important())
            .with_text(".");
        assert_eq!(
            Brackets::default().message(&m, Part::Note),
            "[Note|Found ][Note!|nat][Note|.]"
        );
    }

    #[test]
    fn rendered_expected_found_recovery_aligned_in_the_note() {
        let error = Parts {
            span: Span::new(5, 6),
            text: Message::text("unexpected token."),
            expected: Message::text("\":\", \".\""),
            found: Message::text("\"2\""),
            recovery: Message::text("the command is skipped"),
            help: Message::text("fix it"),
            ..Parts::new(202, "Parsing error")
        };
        let source = SourceId::Unknown;
        let mut printer = Plain::default();
        printer.add_source(source.clone(), "Eval 2.");
        let rendered = printer.render(&error, &source);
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
    fn a_list_under_its_name_from_the_next_line() {
        let error = Parts {
            span: Span::new(5, 6),
            text: Message::text("unexpected token."),
            expected: Message::items(["\":\"", "\":=\""]),
            found: Message::items(["\"2\""]),
            ..Parts::new(301, "Parsing error")
        };
        let source = SourceId::Unknown;
        let mut printer = Plain::default();
        printer.add_source(source.clone(), "def a 2.");
        let rendered = printer.render(&error, &source);
        let lines: Vec<_> = rendered.lines().collect();
        let at = lines.iter().position(|line| line.ends_with("Expected:"));
        let at = at.expect(&rendered);
        assert_eq!(
            lines[at..at + 4],
            [
                "   │       Expected:",
                "   │                 - \":\"",
                "   │                 - \":=\"",
                "   │       Found:    \"2\"",
            ],
            "{rendered}"
        );
    }

    #[test]
    fn without_a_place_the_help_after_the_header() {
        let error = Parts {
            help: Message::text("name it `.snbx`"),
            ..Parts::new(102, "Unknown file extension.")
        };
        let source = SourceId::Unknown;
        let mut printer = Plain::default();
        printer.add_source(source.clone(), "");
        assert_eq!(
            printer.render(&error, &source),
            "[102] Error: Unknown file extension.\nHelp: name it `.snbx`\n"
        );
    }

    /// a diagnostic of its own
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
        let mut printer = Plain::default();
        printer.add_source(source.clone(), "#eval (1");
        let rendered = printer.render(&Unclosed, &source);
        assert!(rendered.starts_with("[999] Error: Unclosed"), "{rendered}");
        assert!(rendered.contains("not closed."), "{rendered}");
        assert!(rendered.contains("Expected: \")\""), "{rendered}");
        assert!(!rendered.contains("Found"), "{rendered}");
    }

    #[test]
    fn report_generation() {
        let error = Parts {
            span: Span::new(10, 20),
            text: Message::text("Detailed error description."),
            ..Parts::new(1002, "Another error")
        };
        let report = report(&Plain::default(), &error, &SourceId::Unknown);
        let dbg_str = format!("{report:?}");
        assert!(dbg_str.contains("Another error"));
        assert!(dbg_str.contains("1002"));
    }
}
