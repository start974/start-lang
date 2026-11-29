use crate::sir::{Expression, ExpressionDefinition, Node, TypeDefinition};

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
