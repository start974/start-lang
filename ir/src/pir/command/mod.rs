//! The commands of `pir`: a module and a type for each one, its keyword and
//! its content; each type is made `Command` by `From`.

pub mod check;
pub mod definition;
pub mod eval;
pub mod help;
pub mod main;
pub mod ty;

pub use check::Check;
pub use definition::Definition;
pub use eval::Eval;
pub use help::Help;
pub use main::Main;
pub use ty::Type;

use crate::location::{Span, Spanned};
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use pretty::RcDoc;

// ============================================================================
// Command
// ============================================================================

#[derive(Debug)]
pub enum Command {
    Main(Main),
    ExpressionDefinition(Definition),
    TypeDefinition(Type),
    Eval(Eval),
    TypeOf(Check),
    Help(Help),
}

impl From<Main> for Command {
    fn from(command: Main) -> Command {
        Command::Main(command)
    }
}

impl From<Definition> for Command {
    fn from(command: Definition) -> Command {
        Command::ExpressionDefinition(command)
    }
}

impl From<Type> for Command {
    fn from(command: Type) -> Command {
        Command::TypeDefinition(command)
    }
}

impl From<Eval> for Command {
    fn from(command: Eval) -> Command {
        Command::Eval(command)
    }
}

impl From<Check> for Command {
    fn from(command: Check) -> Command {
        Command::TypeOf(command)
    }
}

impl From<Help> for Command {
    fn from(command: Help) -> Command {
        Command::Help(command)
    }
}

impl Spanned for Command {
    fn span(&self) -> Span {
        match self {
            Command::Main(command) => command.span(),
            Command::ExpressionDefinition(command) => command.span(),
            Command::TypeDefinition(command) => command.span(),
            Command::Eval(command) => command.span(),
            Command::TypeOf(command) => command.span(),
            Command::Help(command) => command.span(),
        }
    }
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
            Command::Main(command) => command.pretty(b),
            Command::ExpressionDefinition(command) => command.pretty(b),
            Command::TypeDefinition(command) => command.pretty(b),
            Command::Eval(command) => command.pretty(b),
            Command::TypeOf(command) => command.pretty(b),
            Command::Help(command) => command.pretty(b),
        }
    }
}
