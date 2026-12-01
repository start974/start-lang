use crate::printer::DocBuilder;
use crate::sir::printer::{Ann, Pretty, expression_variable, keyword};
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Definition::Expression(def) => def
                .doc
                .as_ref()
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(
                    keyword("def")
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
                    keyword("type")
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Command::Definition(def) => def.pretty(b),
            Command::Eval(expr) => keyword("eval")
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Command::TypeOf(expr) => keyword("typeof")
                .append(Builder::space())
                .append(expr.pretty(b))
                .group(),
            Command::Help(var) => keyword("help")
                .append(Builder::space())
                .append(expression_variable(var.value.as_str()))
                .group(),
        }
    }
}
