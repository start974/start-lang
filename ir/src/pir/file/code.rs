use super::{EndOfInput, end_pretty};
use crate::location::{SourceId, Span, Spanned};
use crate::pir::command;
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::{Token, Trivia};
use pretty::RcDoc;

// ============================================================================
// Command
// ============================================================================

/// what a file of code holds: the definition of an expression (`def`) or of
/// a type (`type`), or a `main`; no `#eval`, `#check` nor `#help`
#[derive(Debug)]
pub enum Command {
    ExpressionDefinition(command::Definition),
    TypeDefinition(command::Type),
    Main(command::Main),
}

impl From<command::Definition> for Command {
    fn from(command: command::Definition) -> Command {
        Command::ExpressionDefinition(command)
    }
}

impl From<command::Type> for Command {
    fn from(command: command::Type) -> Command {
        Command::TypeDefinition(command)
    }
}

impl From<command::Main> for Command {
    fn from(command: command::Main) -> Command {
        Command::Main(command)
    }
}

impl Spanned for Command {
    fn span(&self) -> Span {
        match self {
            Command::ExpressionDefinition(command) => command.span(),
            Command::TypeDefinition(command) => command.span(),
            Command::Main(command) => command.span(),
        }
    }
}

impl Command {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Command::ExpressionDefinition(command) => command.keyword.leading(),
            Command::TypeDefinition(command) => command.keyword.leading(),
            Command::Main(command) => command.keyword.leading(),
        }
    }
}

// ============================================================================
// Code
// ============================================================================

/// a file of code (`.scod`): its commands (a file has one `main`, a second
/// one is an error of the lowering), and the comments before its end
#[derive(Debug)]
pub struct Code {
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
        + AnnotateOperator<'x, Builder::Annot>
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
            Command::ExpressionDefinition(command) => command.pretty(b),
            Command::TypeDefinition(command) => command.pretty(b),
            Command::Main(command) => command.pretty(b),
        }
    }
}

impl<Builder> Pretty<Builder> for Code
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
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
