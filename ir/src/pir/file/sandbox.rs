//! A sandbox (`file_sandbox`): its commands (a query or a definition) and its end.

use super::{EndOfInput, end_pretty};
use crate::location::{SourceId, Span, Spanned};
use crate::pir::printer::Pretty;
use crate::pir::{Definition, Query};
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

/// what a sandbox holds: a query (`#eval`, `#check`, `#help`) or a definition (`def`, `type`);
/// no `main`
#[derive(Debug)]
pub enum Command {
    Query(Query),
    Definition(Definition),
}

impl From<Query> for Command {
    fn from(query: Query) -> Command {
        Command::Query(query)
    }
}

impl From<Definition> for Command {
    fn from(definition: Definition) -> Command {
        Command::Definition(definition)
    }
}

impl Spanned for Command {
    fn span(&self) -> Span {
        match self {
            Command::Query(inner) => inner.span(),
            Command::Definition(inner) => inner.span(),
        }
    }
}

impl Command {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Command::Query(inner) => inner.leading(),
            Command::Definition(inner) => inner.leading(),
        }
    }
}

// ============================================================================
// File Sandbox
// ============================================================================

/// a sandbox (`.snbx`, the TUI): its commands, and the comments before its
/// end
#[derive(Debug)]
pub struct FileSandbox {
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
            Command::Query(inner) => inner.pretty(b),
            Command::Definition(inner) => inner.pretty(b),
        }
    }
}

impl<Builder> Pretty<Builder> for FileSandbox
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
