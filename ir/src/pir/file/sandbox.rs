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

/// what a sandbox holds: the definition of an expression (`def`) or of a type
/// (`type`), `#eval`, `#check` or `#help`; no `main`
#[derive(Debug)]
pub enum Command {
    ExpressionDefinition(command::Definition),
    TypeDefinition(command::Type),
    Eval(command::Eval),
    TypeOf(command::Check),
    Help(command::Help),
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

impl From<command::Eval> for Command {
    fn from(command: command::Eval) -> Command {
        Command::Eval(command)
    }
}

impl From<command::Check> for Command {
    fn from(command: command::Check) -> Command {
        Command::TypeOf(command)
    }
}

impl From<command::Help> for Command {
    fn from(command: command::Help) -> Command {
        Command::Help(command)
    }
}

impl Spanned for Command {
    fn span(&self) -> Span {
        match self {
            Command::ExpressionDefinition(command) => command.span(),
            Command::TypeDefinition(command) => command.span(),
            Command::Eval(command) => command.span(),
            Command::TypeOf(command) => command.span(),
            Command::Help(command) => command.span(),
        }
    }
}

impl Command {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Command::ExpressionDefinition(command) => command.keyword.leading(),
            Command::TypeDefinition(command) => command.keyword.leading(),
            Command::Eval(command) => command.keyword.leading(),
            Command::TypeOf(command) => command.keyword.leading(),
            Command::Help(command) => command.keyword.leading(),
        }
    }
}

// ============================================================================
// Sandbox
// ============================================================================

/// a sandbox (`.snbx`, the TUI): its commands, and the comments before its
/// end
#[derive(Debug)]
pub struct Sandbox {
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
            Command::Eval(command) => command.pretty(b),
            Command::TypeOf(command) => command.pretty(b),
            Command::Help(command) => command.pretty(b),
        }
    }
}

impl<Builder> Pretty<Builder> for Sandbox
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
