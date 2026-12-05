//! A file whose extension gives no kind (3).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use std::path::{Path, PathBuf};

// ============================================================================
// Unknown Extension
// ============================================================================

/// a file whose extension gives no kind (3): at no place of a source, its
/// header and its help only
#[derive(Debug, Clone)]
pub struct UnknownExtension(PathBuf);

impl UnknownExtension {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for UnknownExtension {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for UnknownExtension {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        3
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
