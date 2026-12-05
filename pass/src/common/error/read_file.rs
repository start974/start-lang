//! A file that cannot be read (2).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::{Path, PathBuf};

// ============================================================================
// Read File
// ============================================================================

/// a file that cannot be read (2): at no place of a source, its
/// header and its help only
#[derive(Debug, Clone)]
pub struct ReadFile(PathBuf);

impl ReadFile {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for ReadFile {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for ReadFile {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
    }

    fn title(&self) -> Message {
        super::about("Cannot read file ", &self.0)
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("check that the file exists and that you can read it")
    }
}
