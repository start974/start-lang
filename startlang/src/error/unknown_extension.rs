//! A file whose extension gives no kind (102).

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::PathBuf;

/// a file whose extension gives no kind (102): at no place of a source, its
/// header and its help only
#[derive(Debug, Clone)]
pub struct UnknownExtension(pub(super) PathBuf);

impl Spanned for UnknownExtension {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for UnknownExtension {
    fn code(&self) -> i32 {
        102
    }

    fn title(&self) -> Message {
        super::about("Unknown file extension: ", &self.0)
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("name the file `.scod` (code) or `.snbx` (a sandbox)")
    }
}
