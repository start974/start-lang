//! The file a tool reads: its kind from the extension, its text.

use crate::error::{self, ReadFile, UnknownExtension};
use ir::location::{FileKind, SourceId};
use std::path::Path;

/// the kind of the file at `path`, from its extension; else error 102
pub fn kind_of(path: &Path) -> Result<FileKind, UnknownExtension> {
    FileKind::of(&SourceId::File(path.to_path_buf())).ok_or_else(|| error::unknown_extension(path))
}

/// the kind and the text of the file at `path`; not read without a kind
/// (102), else error 101 if it cannot be read: each error given to `fail`,
/// then `Sandbox` and no text (the tool does not run); `E` the error of
/// the tool
pub fn load<E, F>(path: &Path, mut fail: F) -> (FileKind, String)
where
    E: From<ReadFile> + From<UnknownExtension>,
    F: FnMut(E),
{
    let loaded = kind_of(path).map_err(E::from).and_then(|kind| {
        let content = std::fs::read_to_string(path).map_err(|_| E::from(error::read_file(path)))?;
        Ok((kind, content))
    });
    loaded.unwrap_or_else(|err| {
        fail(err);
        (FileKind::Sandbox, String::new())
    })
}
