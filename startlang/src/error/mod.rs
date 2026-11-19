//! The errors of the tools themselves (a file, the terminal), without a
//! place in a source; those of the passes are `pass::Error`. One module per
//! kind, each a `Diagnostic`.

mod no_terminal;
mod read_file;
mod unknown_extension;
mod write_file;

pub use no_terminal::NoTerminal;
pub use read_file::ReadFile;
pub use unknown_extension::UnknownExtension;
pub use write_file::WriteFile;

use diagnostic::{Diagnostic, Message};
use location::Spanned;
use std::path::Path;

/// an error of a tool itself: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// the file cannot be read (101)
    ReadFile(ReadFile),
    /// the extension of the file gives no kind (102)
    UnknownExtension(UnknownExtension),
    /// the file cannot be written (121)
    WriteFile(WriteFile),
    /// `startlang tui` started without a terminal (131)
    NoTerminal(NoTerminal),
}

pub fn read_file(path: &Path) -> Error {
    Error::ReadFile(ReadFile(path.to_path_buf()))
}

/// `startlang tui` started without a terminal (stdin or stdout redirected)
pub fn no_terminal() -> Error {
    Error::NoTerminal(NoTerminal)
}

pub fn write_file(path: &Path) -> Error {
    Error::WriteFile(WriteFile(path.to_path_buf()))
}

/// a file whose extension gives no kind
pub fn unknown_extension(path: &Path) -> Error {
    Error::UnknownExtension(UnknownExtension(path.to_path_buf()))
}

/// `text`, then `path` quoted and important, then `.`
fn about(text: &str, path: &Path) -> Message {
    Message::text(text)
        .append(Message::quoted(path.to_string_lossy()).important())
        .with_text(".")
}
