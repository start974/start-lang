use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Expression, ExpressionDefinition, Node, TypeDefinition};
use pretty::RcDoc;

// ============================================================================
// Definition
// ============================================================================

/// a definition: of an expression or of a type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Definition {
    Expression(Box<ExpressionDefinition>),
    Type(Box<TypeDefinition>),
}

impl From<ExpressionDefinition> for Definition {
    fn from(def: ExpressionDefinition) -> Definition {
        Definition::Expression(Box::new(def))
    }
}

impl From<TypeDefinition> for Definition {
    fn from(def: TypeDefinition) -> Definition {
        Definition::Type(Box::new(def))
    }
}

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
// Printing
// ============================================================================

/// an item: its documentation before it, then its keyword and its content
impl<Builder> Pretty<Builder> for Definition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Definition::Expression(def) => def
                .doc
                .as_ref()
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(
                    RcDoc::text("def")
                        .annotate_keyword()
                        .append(Builder::space())
                        .append(def.pretty(b))
                        .group(),
                ),
            Definition::Type(def) => def
                .doc
                .as_ref()
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(
                    RcDoc::text("type")
                        .annotate_keyword()
                        .append(Builder::space())
                        .append(def.pretty(b))
                        .group(),
                ),
        }
    }
}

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
