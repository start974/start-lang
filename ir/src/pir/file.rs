use super::Command;
use crate::location::{FileKind, SourceId};
use crate::pir::printer::{Ann, Pretty, node};
use crate::printer::DocBuilder;
use crate::token::Token;
use pretty::RcDoc;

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

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for EndOfInput
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        RcDoc::nil()
    }
}

impl<Builder> Pretty<Builder> for File
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let end = match &self.end {
            // the comments before the end on their own line, as a command
            Some(end) if end.has_comment() && !self.commands.is_empty() => {
                Builder::line().append(node(b, end))
            }
            Some(end) => node(b, end),
            None => Builder::nil(),
        };
        RcDoc::intersperse(
            self.commands.iter().map(|cmd| cmd.pretty(b)),
            Builder::line(),
        )
        .append(end)
    }
}
