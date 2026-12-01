//! An error of a pass, given by its parts: a printer can print any error
//! that gives them.

// the paths the derive writes (`::diagnostic::…`) also inside this crate
extern crate self as diagnostic;

mod message;
mod partial;
pub mod printer;
mod result_errors;

/// `#[derive(Diagnostic)]`: an enum whose variants each hold one
/// `Diagnostic` calls each method on the variant at hand
pub use diagnostic_derive::Diagnostic;
pub use message::Message;
pub use partial::{OrError, Partial, Transpose};
pub use result_errors::{ResultErrors, all};

use location::Spanned;

/// an error of a pass: each part of what it says
pub trait Diagnostic: Spanned {
    /// the tag of its pass (or tool): a `str` of exactly 3 bytes, three
    /// uppercase letters, `"LEX"`; `name` asserts the size
    fn tag(&self) -> &'static str;

    /// its number: one per kind of error in its pass, from 2 (`1` is the
    /// exit code of several errors) to 255; also the exit code of the process
    /// when it is the only error
    fn code(&self) -> u8;

    /// its name, the tag and the number: `LEX-002`; the number alone does not
    /// tell the error, two passes count from 2
    fn name(&self) -> String {
        let tag = self.tag();
        assert_eq!(tag.len(), 3, "the tag `{tag}` is not 3 bytes long");
        format!("{tag}-{:03}", self.code())
    }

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
