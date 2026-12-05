//! A file of code (`file_code`): its commands (a definition or the `main`) and its end.

use super::{EndOfInput, end_pretty};
use crate::location::{SourceId, Span, Spanned};
use crate::pir::printer::Pretty;
use crate::pir::{Definition, Main};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::{Token, Trivia};
use pretty::RcDoc;

// ============================================================================
// Command
// ============================================================================

/// what a file of code holds: a definition (`def`, `type`) or a `main`; no query
#[derive(Debug)]
pub enum Command {
    Definition(Definition),
    Main(Main),
}

impl From<Definition> for Command {
    fn from(definition: Definition) -> Command {
        Command::Definition(definition)
    }
}

impl From<Main> for Command {
    fn from(main: Main) -> Command {
        Command::Main(main)
    }
}

impl Spanned for Command {
    fn span(&self) -> Span {
        match self {
            Command::Definition(inner) => inner.span(),
            Command::Main(inner) => inner.span(),
        }
    }
}

impl Command {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Command::Definition(inner) => inner.leading(),
            Command::Main(inner) => inner.keyword.leading(),
        }
    }
}

// ============================================================================
// File Code
// ============================================================================

/// a file of code (`.scod`): its commands (a file has one `main`, a second
/// one is an error of the lowering), and the comments before its end
#[derive(Debug)]
pub struct FileCode {
    /// where the file comes from
    pub source: SourceId,
    pub commands: Vec<Command>,
    /// `None` when the file could not be parsed up to its end
    pub end: Option<Token<EndOfInput>>,
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Command
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Command::Definition(inner) => inner.pretty(b),
            Command::Main(inner) => inner.pretty(b),
        }
    }
}

impl<Builder> Pretty<Builder> for FileCode
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::intersperse(
            self.commands.iter().map(|cmd| cmd.pretty(b)),
            Builder::line(),
        )
        .append(end_pretty(&self.end, !self.commands.is_empty(), b))
    }
}
