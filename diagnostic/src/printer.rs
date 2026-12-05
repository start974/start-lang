//! Printing of the errors: each piece of a message
//! annotated with the part of the error it is in and whether it is
//! important (`Ann`); an `ErrorPrinter` gives each annotation its look, and
//! the label under the code its color.

use crate::message::MessageKind;
use crate::{Diagnostic, Message};
use ariadne::{Cache, Color, Config, Fmt as _, IndexType, Label, ReportKind, Source};
use location::{SourceId, Span};
use std::fmt::{self, Write as _};

// ============================================================================
// Annotations
// ============================================================================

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

// ============================================================================
// Printer
// ============================================================================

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

    /// the configuration of ariadne for a report: byte offsets, colored when
    /// `colored`; a printer can give another
    fn config(&self) -> Config {
        // without `with_color`, `auto-color` colors the frame of `Plain` in a
        // terminal
        Config::default()
            .with_index_type(IndexType::Byte)
            .with_color(self.colored())
    }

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

// ============================================================================
// Sources
// ============================================================================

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

// ============================================================================
// Plain
// ============================================================================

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

// ============================================================================
// Message
// ============================================================================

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

// ============================================================================
// Report
// ============================================================================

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
    let loc = Location {
        id,
        span: err.span(),
    };
    let mut report_builder = Report::build(ReportKind::Error, loc)
        .with_config(printer.config())
        .with_code(err.name())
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
// the `Parts` of the integration tests
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(test)]
mod tests {
    use super::*;
    use common::Parts;

    #[test]
    fn write_message_indents_each_depth_its_bullet() {
        let m = Message::text("in:").append(Message::item("a").with_nested(Message::item("b")));
        let mut out = String::new();
        write_message(&Plain::default(), &m, Part::Note, 1, &mut out).unwrap();
        assert_eq!(out, "in:\n  * a\n    + b");
    }

    #[test]
    fn write_message_bullets_again_from_the_first() {
        let mut out = String::new();
        write_message(
            &Plain::default(),
            &Message::item("a"),
            Part::Note,
            3,
            &mut out,
        )
        .unwrap();
        assert_eq!(out, "      - a");
    }

    #[test]
    fn location_is_the_span_in_the_source() {
        let id = SourceId::Unknown;
        let loc = Location {
            id: &id,
            span: Span::new(2, 5),
        };
        use ariadne::Span as _;
        assert_eq!((loc.start(), loc.end(), loc.source()), (2, 5, &id));
    }

    #[test]
    fn no_note_without_expected_found_recovery() {
        let error = Parts {
            help: Message::text("help"),
            ..Parts::new(2, "Error")
        };
        assert_eq!(note(&Plain::default(), &error), None);
    }

    #[test]
    fn note_names_aligned_on_the_longest_given() {
        let error = Parts {
            expected: Message::text("a"),
            found: Message::text("b"),
            ..Parts::new(2, "Error")
        };
        assert_eq!(
            note(&Plain::default(), &error).as_deref(),
            Some("\nExpected: a\nFound:    b")
        );
    }

    #[test]
    fn note_lines_of_a_message_under_its_text() {
        let error = Parts {
            found: Message::text("a").with_line().with_text("b"),
            ..Parts::new(2, "Error")
        };
        assert_eq!(
            note(&Plain::default(), &error).as_deref(),
            Some("\nFound: a\n       b")
        );
    }

    #[test]
    fn report_generation() {
        let error = Parts {
            span: Span::new(10, 20),
            text: Message::text("Detailed error description."),
            ..Parts::new(3, "Another error")
        };
        let report = report(&Plain::default(), &error, &SourceId::Unknown);
        let dbg_str = format!("{report:?}");
        assert!(dbg_str.contains("Another error"));
        assert!(dbg_str.contains("TST-003"));
    }
}
