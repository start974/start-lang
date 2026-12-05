//! The errors of `common`: reading a file (2), its extension (3); one module
//! per kind, each a `Diagnostic` at no place of a source.

mod read_file;
mod unknown_extension;

pub use read_file::ReadFile;
pub use unknown_extension::UnknownExtension;

use diagnostic::{Diagnostic, Message};
use location::Spanned;
use std::path::Path;

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "COM";

/// `text`, then `path` quoted and important, then `.`
fn about(text: &str, path: &Path) -> Message {
    Message::text(text)
        .append(Message::quoted(path.to_string_lossy()).important())
        .with_text(".")
}

// ============================================================================
// Error
// ============================================================================

/// an error every tool can give: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a file cannot be read (2)
    ReadFile(ReadFile),
    /// the extension of a file gives no kind (3)
    UnknownExtension(UnknownExtension),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<ReadFile> for Error {
    fn from(err: ReadFile) -> Self {
        Error::ReadFile(err)
    }
}

impl From<UnknownExtension> for Error {
    fn from(err: UnknownExtension) -> Self {
        Error::UnknownExtension(err)
    }
}
