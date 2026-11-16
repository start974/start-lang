use crate::location::SourceId;
use crate::sir::{Command, Documentation};

// ============================================================================
// File
// ============================================================================

/// commands of a file, in source order, and its module documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// the first `(** … *)` of the file, followed by a blank line
    pub module_doc: Option<Documentation>,
    pub commands: Vec<Command>,
}
