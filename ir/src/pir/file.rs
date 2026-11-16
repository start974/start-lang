use super::Command;
use crate::location::SourceId;
use crate::token::Token;

// ============================================================================
// End Of Input
// ============================================================================

#[derive(Debug, Default)]
pub struct EndOfInput;

// ============================================================================
// File
// ============================================================================
/// commands of a file, and the comments before its end; empty by default
#[derive(Debug, Default)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    pub commands: Vec<Command>,
    /// `None` when the file could not be parsed up to its end
    pub end: Option<Token<EndOfInput>>,
}
