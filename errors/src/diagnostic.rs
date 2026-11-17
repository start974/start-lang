//! An error of a pass, given by its parts: a printer can print any error
//! that gives them, without an `Error` in between.

#![allow(deprecated)] // `Error` until the printer takes a `Diagnostic`

use crate::error::Error;
use crate::message::Message;
use location::Spanned;

/// an error of a pass: each part of what it says
pub trait Diagnostic: Spanned {
    /// its code: one per kind of error, a hundred per pass
    fn code(&self) -> i32;

    /// its title, the header
    fn title(&self) -> &'static str;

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
        fn title(&self) -> &'static str {
            "Bare"
        }
        fn text(&self) -> Message {
            Message::text("bare.")
        }
    }

    #[test]
    fn its_parts_put_together_and_nothing_said_left_out() {
        let err = Bare(Span::new(2, 4)).to_error();
        assert_eq!((err.code(), err.span()), (999, Span::new(2, 4)));
        assert!(err.text().is_some());
        assert!(err.named().is_empty());
        assert!(err.help().is_none());
    }
}
