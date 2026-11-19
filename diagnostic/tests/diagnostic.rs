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
    fn code(&self) -> i32 {
        999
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
    fn code(&self) -> i32 {
        998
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
    assert_eq!((bare.code(), bare.span()), (999, Span::new(0, 1)));
    assert_eq!((noted.code(), noted.span()), (998, Span::new(4, 6)));
    assert!(bare.help().is_nil());
    assert!(!noted.help().is_nil());
}

#[test]
fn nothing_said_by_default() {
    let err = Bare(Span::new(2, 4));
    assert_eq!((err.code(), err.span()), (999, Span::new(2, 4)));
    assert!(!err.text().is_nil());
    assert!(
        [err.expected(), err.found(), err.recovery(), err.help()]
            .iter()
            .all(Message::is_nil)
    );
}
