use crate::location::SourceId;
use crate::sir::{Command, Definition, Documentation};

// ============================================================================
// File
// ============================================================================

/// what a file holds, by its kind
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// a `.scod`: definitions only
    Code(Vec<Definition>),
    /// a `.snbx`, an input of the TUI: definitions and commands, in source
    /// order
    Sandbox(Vec<Command>),
}

/// the content of a file, and its module documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// the first `(** … *)` of the file, followed by a blank line
    pub module_doc: Option<Documentation>,
    pub content: Content,
}
