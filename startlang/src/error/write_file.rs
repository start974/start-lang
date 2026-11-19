//! A file that cannot be written (121).

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::PathBuf;

/// a file that cannot be written (121): at no place of a source, its header
/// and its help only
#[derive(Debug, Clone)]
pub struct WriteFile(pub(super) PathBuf);

impl Spanned for WriteFile {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for WriteFile {
    fn code(&self) -> i32 {
        121
    }

    fn title(&self) -> Message {
        super::about("Cannot write file ", &self.0)
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("check that the directory exists and that you can write in it")
    }
}
