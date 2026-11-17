use super::{Expression, ExpressionDefinition, TypeDefinition, Variable, operator};
use crate::location::{Span, Spanned};
use crate::token::Token;

pub mod keyword;

use keyword::*;

// ============================================================================
// Command Kind
// ============================================================================

#[derive(Debug)]
pub enum CommandKind {
    ExpressionDefinition {
        keyword: Token<keyword::Definition>,
        def: Box<ExpressionDefinition>,
    },
    TypeDefinition {
        keyword: Token<keyword::Type>,
        def: TypeDefinition,
    },
    Eval {
        keyword: Token<keyword::Eval>,
        expr: Expression,
    },
    TypeOf {
        keyword: Token<keyword::Check>,
        expr: Expression,
    },
    Help {
        keyword: Token<HelpKeyword>,
        var: Variable,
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
