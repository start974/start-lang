//! `ErrorPrinter`, `Plain`, `Sources`: what an error prints

mod common;

use ariadne::{Cache, Color};
use common::Parts;
use diagnostic::printer::{Ann, ErrorPrinter, Part, Plain, Sources};
use diagnostic::{Diagnostic, Message};
use location::{SourceId, Span, Spanned};
use std::fmt;

/// writes each piece as `[part|text]`, `!` when important
#[derive(Default)]
struct Brackets(Sources);

impl ErrorPrinter for Brackets {
    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let mark = if ann.important { "!" } else { "" };
        write!(out, "[{:?}{mark}|{text}]", ann.part)
    }

    fn label(&self) -> Color {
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
        ..Parts::new(3, "Parsing error")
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
        ..Parts::new(2, "Parsing error")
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
        ..Parts::new(3, "Unknown file extension.")
    };
    let source = SourceId::Unknown;
    let mut printer = Plain::default();
    printer.add_source(source.clone(), "");
    assert_eq!(
        printer.render(&error, &source),
        "[TST-003] Error: Unknown file extension.\nHelp: name it `.snbx`\n"
    );
}

#[test]
fn a_source_added_twice_is_the_last_one() {
    let error = Parts {
        span: Span::new(0, 3),
        text: Message::text("here."),
        ..Parts::new(1, "Error")
    };
    let source = SourceId::Unknown;
    let mut printer = Plain::default();
    printer.add_source(source.clone(), "old");
    printer.add_source(source.clone(), "new");
    let rendered = printer.render(&error, &source);
    assert!(rendered.contains("new"), "{rendered}");
    assert!(!rendered.contains("old"), "{rendered}");
}

/// a diagnostic of its own
struct Unclosed;

impl Spanned for Unclosed {
    fn span(&self) -> Span {
        Span::new(6, 7)
    }
}

impl Diagnostic for Unclosed {
    fn tag(&self) -> &'static str {
        "TST"
    }
    fn code(&self) -> u8 {
        9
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
    assert!(
        rendered.starts_with("[TST-009] Error: Unclosed"),
        "{rendered}"
    );
    assert!(rendered.contains("not closed."), "{rendered}");
    assert!(rendered.contains("Expected: \")\""), "{rendered}");
    assert!(!rendered.contains("Found"), "{rendered}");
}

#[test]
fn without_a_place_the_note_then_the_help_after_the_header() {
    let error = Parts {
        expected: Message::text("a file"),
        help: Message::text("give one"),
        ..Parts::new(4, "No file.")
    };
    let source = SourceId::Unknown;
    let mut printer = Plain::default();
    printer.add_source(source.clone(), "");
    assert_eq!(
        printer.render(&error, &source),
        "[TST-004] Error: No file.\nNote: \nExpected: a file\nHelp: give one\n"
    );
    // on stderr: only that it writes
    printer.eprint(&error, &source);
}

/// as `Plain`, colored: its label, its frame and the names of the note
#[derive(Default)]
struct Colored(Sources);

impl ErrorPrinter for Colored {
    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }

    fn label(&self) -> Color {
        Color::Red
    }

    fn colored(&self) -> bool {
        true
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
fn colored_the_label_and_the_names_of_the_note() {
    let source = SourceId::Unknown;
    let mut printer = Colored::default();
    printer.add_source(source.clone(), "#eval (1");
    let rendered = printer.render(&Unclosed, &source);
    // the colors themselves: none outside a terminal (`auto-color`)
    assert!(rendered.contains("not closed."), "{rendered}");
    assert!(rendered.contains("Expected"), "{rendered}");
    assert_eq!(Plain::default().label(), Color::Primary);
}
