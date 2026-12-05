//! What every tool can fail on, before and after the passes: reading a file
//! (COM-002), its extension (COM-003). Not a pass: it has no input
//! and no output, only these functions and their errors, each at no place of
//! a source, so a tool holds them in its own error, as it holds those of the
//! passes.

mod error;

pub use error::{Error, ReadFile, UnknownExtension};

use ir::location::{FileKind, SourceId};
use std::path::Path;

// ============================================================================
// Kind
// ============================================================================

/// the kind of the file at `path`, from its extension; else `UnknownExtension`
pub fn kind_of(path: &Path) -> Result<FileKind, UnknownExtension> {
    FileKind::of(&SourceId::File(path.to_path_buf())).ok_or_else(|| UnknownExtension::new(path))
}

// ============================================================================
// Read
// ============================================================================

/// the kind and the text of the file at `path`: not read without a kind
/// (`UnknownExtension`), then `ReadFile` if it cannot be read
pub fn read(path: &Path) -> Result<(FileKind, String), Error> {
    let kind = kind_of(path)?;
    let text = std::fs::read_to_string(path).map_err(|_| ReadFile::new(path))?;
    Ok((kind, text))
}
