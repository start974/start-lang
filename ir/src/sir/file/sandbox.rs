use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Definition, Expression, Node};
use pretty::RcDoc;

// ============================================================================
// Command
// ============================================================================

/// what a sandbox runs: a definition or a command
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Definition(Definition),
    Eval(Expression),
    TypeOf(Expression),
    /// the name asked for
    Help(Node<String>),
}

impl From<Definition> for Command {
    fn from(def: Definition) -> Command {
        Command::Definition(def)
    }
}

// ============================================================================
// Sandbox
// ============================================================================

/// what a `.snbx` or an input of the TUI holds: definitions and commands, in
/// source order
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sandbox {
    pub commands: Vec<Command>,
}

// ============================================================================
// Printing
// ============================================================================

/// an item: its keyword and its content
impl<Builder> Pretty<Builder> for Command
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Command::Definition(def) => def.pretty(b),
            Command::Eval(expr) => RcDoc::text("eval")
                .annotate_keyword()
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Command::TypeOf(expr) => RcDoc::text("typeof")
                .annotate_keyword()
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Command::Help(var) => RcDoc::text("help")
                .annotate_keyword()
                .append(Builder::space())
                .append(RcDoc::text(var.value.as_str()).annotate_expression_variable())
                .group(),
        }
    }
}

/// its commands, one per line
impl<Builder> Pretty<Builder> for Sandbox
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::intersperse(
            self.commands.iter().map(|cmd| cmd.pretty(b)),
            Builder::hardline(),
        )
    }
}
