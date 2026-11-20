use super::{Expression, ExpressionDefinition, TypeDefinition, Variable};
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
// Command
// ============================================================================

#[derive(Debug)]
pub enum Command {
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

impl Spanned for Command {
    fn span(&self) -> Span {
        let span_keyword = match self {
            Command::ExpressionDefinition { keyword, .. } => keyword.span(),
            Command::TypeDefinition { keyword, .. } => keyword.span(),
            Command::Eval { keyword, .. } => keyword.span(),
            Command::TypeOf { keyword, .. } => keyword.span(),
            Command::Help { keyword, .. } => keyword.span(),
        };
        let span_content = match self {
            Command::ExpressionDefinition { def, .. } => def.span(),
            Command::TypeDefinition { def, .. } => def.span(),
            Command::Eval { expr, .. } => expr.span(),
            Command::TypeOf { expr, .. } => expr.span(),
            Command::Help { var, .. } => var.span(),
        };
        span_keyword + span_content
    }
}
