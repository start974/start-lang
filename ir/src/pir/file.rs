use super::Command;
use crate::location::{FileKind, SourceId};
use crate::token::Token;

// ============================================================================
// End Of Input
// ============================================================================

#[derive(Debug, Default)]
pub struct EndOfInput;

// ============================================================================
// File
// ============================================================================
/// commands of a file, and the comments before its end
#[derive(Debug)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// what it adds to its module: the scope of its names, its commands
    pub kind: FileKind,
    pub commands: Vec<Command>,
    /// `None` when the file could not be parsed up to its end
    pub end: Option<Token<EndOfInput>>,
}
