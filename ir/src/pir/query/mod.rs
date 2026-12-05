//! The queries of `pir` (`query`): `#eval`, `#check` and `#help`, each its
//! keyword and its content.

use crate::location::{Span, Spanned};
use crate::pir::{Expression, ExpressionName};
use crate::printer::{Annotation, DocBuilder, Pretty, keyworded};
use crate::token::{Token, Trivia};
use pretty::RcDoc;

pub mod check;
pub mod eval;
pub mod help;

// ============================================================================
// Query
// ============================================================================

/// a query: `#eval` and an expression, `#check` and an expression, `#help` and a name
#[derive(Debug)]
pub enum Query {
    /// `#eval expr`
    Eval {
        keyword: Token<eval::Keyword>,
        expr: Box<Expression>,
    },
    /// `#check expr`
    Check {
        keyword: Token<check::Keyword>,
        expr: Box<Expression>,
    },
    /// `#help name`
    Help {
        keyword: Token<help::Keyword>,
        var: Box<Token<ExpressionName>>,
    },
}

impl Spanned for Query {
    fn span(&self) -> Span {
        match self {
            Query::Eval { keyword, expr } => keyword.span() + expr.span(),
            Query::Check { keyword, expr } => keyword.span() + expr.span(),
            Query::Help { keyword, var } => keyword.span() + var.span(),
        }
    }
}

impl Query {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Query::Eval { keyword, .. } => keyword.leading(),
            Query::Check { keyword, .. } => keyword.leading(),
            Query::Help { keyword, .. } => keyword.leading(),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Query
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Query::Eval { keyword, expr } => keyworded(keyword, expr.pretty(b), b),
            Query::Check { keyword, expr } => keyworded(keyword, expr.pretty(b), b),
            Query::Help { keyword, var } => keyworded(keyword, var.pretty(b), b),
        }
    }
}
