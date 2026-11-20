//! `Diagnostic`: its defaults, and its derive

use diagnostic::{Diagnostic, Message};
use location::{Span, Spanned};

/// an error that only gives what it must
struct Bare(Span);

impl Spanned for Bare {
    fn span(&self) -> Span {
        self.0
    }
}

impl Diagnostic for Bare {
    fn tag(&self) -> &'static str {
        "TST"
    }
    fn code(&self) -> u8 {
        9
    }
    fn title(&self) -> Message {
        Message::text("Bare")
    }
    fn text(&self) -> Message {
        Message::text("bare.")
    }
}

/// another diagnostic, that says more
struct Noted(Span);

impl Spanned for Noted {
    fn span(&self) -> Span {
        self.0
    }
}

impl Diagnostic for Noted {
    fn tag(&self) -> &'static str {
        "TST"
    }
    fn code(&self) -> u8 {
        8
    }
    fn title(&self) -> Message {
        Message::text("Noted")
    }
    fn text(&self) -> Message {
        Message::text("noted.")
    }
    fn help(&self) -> Message {
        Message::text("fix it")
    }
}

/// either one: each part from the variant at hand
#[derive(Spanned, Diagnostic)]
enum Either {
    Bare(Bare),
    Noted(Noted),
}

#[test]
fn a_derived_enum_gives_the_parts_of_its_variant() {
    let bare = Either::Bare(Bare(Span::new(0, 1)));
    let noted = Either::Noted(Noted(Span::new(4, 6)));
    assert_eq!((bare.code(), bare.span()), (9, Span::new(0, 1)));
    assert_eq!((noted.code(), noted.span()), (8, Span::new(4, 6)));
    assert!(bare.help().is_nil());
    assert!(!noted.help().is_nil());
}

#[test]
fn nothing_said_by_default() {
    let err = Bare(Span::new(2, 4));
    assert_eq!((err.code(), err.span()), (9, Span::new(2, 4)));
    assert!(!err.text().is_nil());
    assert!(
        [err.expected(), err.found(), err.recovery(), err.help()]
            .iter()
            .all(Message::is_nil)
    );
}

#[test]
fn the_name_is_the_tag_and_the_number() {
    assert_eq!(Bare(Span::new(0, 1)).name(), "TST-009");
    assert_eq!(Either::Noted(Noted(Span::new(0, 1))).name(), "TST-008");
}

/// a tag of 4 letters
struct LongTag;

impl Spanned for LongTag {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for LongTag {
    fn tag(&self) -> &'static str {
        "LEXX"
    }
    fn code(&self) -> u8 {
        2
    }
    fn title(&self) -> Message {
        Message::text("Long")
    }
    fn text(&self) -> Message {
        Message::nil()
    }
}

#[test]
#[should_panic(expected = "is not 3 bytes long")]
fn a_tag_of_another_size_is_refused() {
    LongTag.name();
}
