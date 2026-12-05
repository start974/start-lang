//! The errors of `startlang run`: its own (no `main`, RUN-002), the common
//! ones (its file), then every pass it chains.

use diagnostic::{Diagnostic, Message};
use location::{Span, Spanned};
use pass::{common, inference, lexing, lowering, parsing, resolution, type_checking};
use std::path::{Path, PathBuf};

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this tool
const TAG: &str = "RUN";

// ============================================================================
// Missing main
// ============================================================================

/// a file of code run without a `main` (RUN-002): at no place of a source,
/// its header and its help only
#[derive(Debug, Clone)]
pub struct MissingMain(PathBuf);

impl MissingMain {
    /// the file at `path`
    pub fn new(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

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
        2
    }

    fn title(&self) -> Message {
        Message::text("No `main` in the file ")
            .append(Message::quoted(self.0.to_string_lossy()).important())
            .with_text(".")
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("add `main : u8 := 0` to the file, or run a sandbox (`.snbx`)")
    }
}

// ============================================================================
// Error
// ============================================================================

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a file of code without a `main` (2)
    MissingMain(MissingMain),
    /// reading the file (2, 3)
    Common(common::Error),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    Inference(inference::Error),
    TypeChecking(type_checking::Error),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<MissingMain> for Error {
    fn from(err: MissingMain) -> Self {
        Error::MissingMain(err)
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

impl From<lowering::Error> for Error {
    fn from(err: lowering::Error) -> Self {
        Error::Lowering(err)
    }
}

impl From<resolution::Error> for Error {
    fn from(err: resolution::Error) -> Self {
        Error::Resolution(err)
    }
}

impl From<inference::Error> for Error {
    fn from(err: inference::Error) -> Self {
        Error::Inference(err)
    }
}

impl From<type_checking::Error> for Error {
    fn from(err: type_checking::Error) -> Self {
        Error::TypeChecking(err)
    }
}
