//! The errors of `startlang format`: its own (a file that cannot be written,
//! FMT-002), the common ones (reading its file), then the passes it chains.

use diagnostic::{Diagnostic, Message};
use location::{Span, Spanned};
use pass::{common, lexing, parsing};
use std::path::{Path, PathBuf};

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this tool
const TAG: &str = "FMT";

// ============================================================================
// Write File
// ============================================================================

/// a file that cannot be written (FMT-002): at no place of a source, its
/// header and its help only
#[derive(Debug, Clone)]
pub struct WriteFile(PathBuf);

impl WriteFile {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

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
        2
    }

    fn title(&self) -> Message {
        Message::text("Cannot write file ")
            .append(Message::quoted(self.0.to_string_lossy()).important())
            .with_text(".")
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("check that the directory exists and that you can write in it")
    }
}

// ============================================================================
// Error
// ============================================================================

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a file that cannot be written (2)
    WriteFile(WriteFile),
    /// reading the file (2, 3)
    Common(common::Error),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<WriteFile> for Error {
    fn from(err: WriteFile) -> Self {
        Error::WriteFile(err)
    }
}

impl From<common::Error> for Error {
    fn from(err: common::Error) -> Self {
        Error::Common(err)
    }
}

impl From<lexing::Error> for Error {
    fn from(err: lexing::Error) -> Self {
        Error::Lexing(err)
    }
}

impl From<parsing::Error> for Error {
    fn from(err: parsing::Error) -> Self {
        Error::Parsing(err)
    }
}
