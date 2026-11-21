//! The errors of `common`: reading a file (101), its extension (102), writing
//! it (103); one module per kind, each a `Diagnostic` at no place of a source.

mod read_file;
mod unknown_extension;
mod write_file;

pub use read_file::ReadFile;
pub use unknown_extension::UnknownExtension;
pub use write_file::WriteFile;

use diagnostic::{Diagnostic, Message};
use location::Spanned;
use std::path::Path;

/// the tag of the errors of this pass
const TAG: &str = "COM";

/// `text`, then `path` quoted and important, then `.`
fn about(text: &str, path: &Path) -> Message {
    Message::text(text)
        .append(Message::quoted(path.to_string_lossy()).important())
        .with_text(".")
}

/// an error every tool can give: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// a file cannot be read (101)
    ReadFile(ReadFile),
    /// the extension of a file gives no kind (102)
    UnknownExtension(UnknownExtension),
    /// a file cannot be written (103)
    WriteFile(WriteFile),
}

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

impl From<WriteFile> for Error {
    fn from(err: WriteFile) -> Self {
        Error::WriteFile(err)
    }
}
