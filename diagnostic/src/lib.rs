//! An error of a pass, given by its parts: a printer can print any error
//! that gives them, without an `Error` in between.

// the paths the derive writes (`::diagnostic::…`) also inside this crate
extern crate self as diagnostic;

mod error;
mod message;
mod partial;
pub mod printer;
mod result_errors;

/// `#[derive(Diagnostic)]`: an enum whose variants each hold one
/// `Diagnostic` calls each method on the variant at hand
pub use diagnostic_derive::Diagnostic;
#[allow(deprecated)]
pub use error::{Error, Errors};
pub use message::Message;
pub use partial::{Partial, Transpose};
pub use result_errors::{ResultErrors, all};

use location::Spanned;

/// an error of a pass: each part of what it says
pub trait Diagnostic: Spanned {
    /// its code: one per kind of error, a hundred per pass
    fn code(&self) -> i32;

    /// its title, the header
    fn title(&self) -> Message;

    /// what is wrong, under the span
    fn text(&self) -> Message;

    /// what the pass expected here, for the note; nothing by default
    fn expected(&self) -> Message {
        Message::nil()
    }

    /// what it found instead, for the note; nothing by default
    fn found(&self) -> Message {
        Message::nil()
    }

    /// how the pass went on, for the note; nothing by default
    fn recovery(&self) -> Message {
        Message::nil()
    }

    /// how to fix it; nothing by default
    fn help(&self) -> Message {
        Message::nil()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use location::Span;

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
}
