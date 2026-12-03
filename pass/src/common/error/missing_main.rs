//! A file of code run without a `main` (5).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::{Path, PathBuf};

/// a file of code run without a `main` (5): at no place of a source, its
/// header and its help only
#[derive(Debug, Clone)]
pub struct MissingMain(PathBuf);

impl MissingMain {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

impl Spanned for MissingMain {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for MissingMain {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        5
    }

    fn title(&self) -> Message {
        super::about("No `main` in the file ", &self.0)
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("add `main : u8 := 0` to the file, or run a sandbox (`.snbx`)")
    }
}
