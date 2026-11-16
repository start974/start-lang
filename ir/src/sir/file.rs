use crate::location::{FileKind, SourceId};
use crate::sir::{Command, Documentation};

// ============================================================================
// File
// ============================================================================

/// commands of a file, in source order, and its module documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// what it adds to its module: the scope of its names, its commands
    pub kind: FileKind,
    /// the first `(** … *)` of the file, followed by a blank line
    pub module_doc: Option<Documentation>,
    pub commands: Vec<Command>,
}
