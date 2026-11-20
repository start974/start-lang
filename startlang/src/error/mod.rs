//! The errors of the tools themselves (a file, the terminal), without a
//! place in a source. One module per kind, each a `Diagnostic`; each tool
//! holds the ones it gives, with those of the passes it chains, in its own
//! error (`run::Error`, `format::Error`, `tui::Error`, `lsp::Error`).

mod no_terminal;
mod read_file;
mod unknown_extension;
mod write_file;

pub use no_terminal::NoTerminal;
pub use read_file::ReadFile;
pub use unknown_extension::UnknownExtension;
pub use write_file::WriteFile;

use diagnostic::Message;
use std::path::Path;

pub fn read_file(path: &Path) -> ReadFile {
    ReadFile(path.to_path_buf())
}

pub fn write_file(path: &Path) -> WriteFile {
    WriteFile(path.to_path_buf())
}

/// a file whose extension gives no kind
pub fn unknown_extension(path: &Path) -> UnknownExtension {
    UnknownExtension(path.to_path_buf())
}

/// `text`, then `path` quoted and important, then `.`
fn about(text: &str, path: &Path) -> Message {
    Message::text(text)
        .append(Message::quoted(path.to_string_lossy()).important())
        .with_text(".")
}
