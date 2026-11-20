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
pub use partial::{Partial, Transpose};
pub use result_errors::{ResultErrors, all};

use location::Spanned;

/// an error of a pass: each part of what it says
pub trait Diagnostic: Spanned {
    /// its code: one per kind of error, a hundred per pass (`1xx` the common
    /// errors), one thousand and more for the errors of a tool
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
