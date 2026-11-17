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
