//! What a file adds to a module, from its extension.

use crate::SourceId;
use std::path::Path;

// ============================================================================
// FileKind
// ============================================================================

/// what a file adds to a module, from its extension
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// `.scod`: executable code; a name is defined once, used anywhere in
    /// the file; no command
    Code,
    /// `.snbx`, the TUI: each name is the last one defined before its use;
    /// the commands (`eval`, `typeof`, `help`) allowed
    Sandbox,
}

impl FileKind {
    /// the kind of `source`: an input of the TUI is a sandbox, a file or a
    /// URL by its extension; `None` for another extension, or none
    pub fn of(source: &SourceId) -> Option<FileKind> {
        let path = match source {
            SourceId::Unknown => return None,
            SourceId::Tui(_) => return Some(FileKind::Sandbox),
            SourceId::File(path) => path.as_path(),
            SourceId::Url(url) => Path::new(url),
        };
        match path.extension()?.to_str()? {
            "scod" => Some(FileKind::Code),
            "snbx" => Some(FileKind::Sandbox),
            _ => None,
        }
    }
}
