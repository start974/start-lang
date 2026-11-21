//! A file that cannot be written (103).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::{Path, PathBuf};

/// a file that cannot be written (103): at no place of a source, its header and its help only
#[derive(Debug, Clone)]
pub struct WriteFile(PathBuf);

impl WriteFile {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

impl Spanned for WriteFile {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for WriteFile {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        4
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
