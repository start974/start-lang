//! The formatting of the queries.

use super::token::command_keyword;
use crate::formatting::Formatting;
use ir::pir::Query;

// ============================================================================
// Query
// ============================================================================

impl Formatting for Query {
    fn format(self) -> Self {
        match self {
            Query::Eval { keyword, expr } => Query::Eval {
                keyword: command_keyword(keyword),
                expr: Box::new(expr.format()),
            },
            Query::Check { keyword, expr } => Query::Check {
                keyword: command_keyword(keyword),
                expr: Box::new(expr.format()),
            },
            Query::Help { keyword, var } => Query::Help {
                keyword: command_keyword(keyword),
                var: Box::new(var.format()),
            },
        }
    }
}
