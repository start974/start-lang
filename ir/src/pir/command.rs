use super::{Expression, ExpressionDefinition, TypeDefinition, Variable, operator};
use crate::location::{Span, Spanned};
use crate::token::Token;

// ============================================================================
// Keyword
// ============================================================================
#[derive(Debug)]
pub struct Definition;

#[derive(Debug)]
pub struct Type;

#[derive(Debug)]
pub struct Eval;

#[derive(Debug)]
pub struct Check;

#[derive(Debug)]
pub struct Help;

// ============================================================================
// Command Kind
// ============================================================================

#[derive(Debug)]
pub enum CommandKind {
    ExpressionDefinition {
        keyword: Token<Definition>,
        def: Box<ExpressionDefinition>,
    },
    TypeDefinition {
        keyword: Token<Type>,
        def: Box<TypeDefinition>,
    },
    Eval {
        keyword: Token<Eval>,
        expr: Box<Expression>,
    },
    TypeOf {
        keyword: Token<Check>,
        expr: Box<Expression>,
    },
    Help {
        keyword: Token<Help>,
        var: Box<Variable>,
    },
}

impl Spanned for CommandKind {
    fn span(&self) -> Span {
        let span_keyword = match self {
            CommandKind::ExpressionDefinition { keyword, .. } => keyword.span(),
            CommandKind::TypeDefinition { keyword, .. } => keyword.span(),
            CommandKind::Eval { keyword, .. } => keyword.span(),
            CommandKind::TypeOf { keyword, .. } => keyword.span(),
            CommandKind::Help { keyword, .. } => keyword.span(),
        };
        let span_content = match self {
            CommandKind::ExpressionDefinition { def, .. } => def.span(),
            CommandKind::TypeDefinition { def, .. } => def.span(),
            CommandKind::Eval { expr, .. } => expr.span(),
            CommandKind::TypeOf { expr, .. } => expr.span(),
            CommandKind::Help { var, .. } => var.span(),
        };
        span_keyword + span_content
    }
}

// ============================================================================
// Command
// ============================================================================
#[derive(Debug)]
pub struct Command {
    pub kind: CommandKind,
    pub dot: Token<operator::Dot>,
}

impl Spanned for Command {
    fn span(&self) -> Span {
        self.kind.span() + self.dot.span()
    }
}
