//! The parsing of the queries: `#eval`, `#check` and `#help`.

use super::expression::expression;
use super::{Parse, Tokens, kind, variable};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{Query, Token, TokenKind};

// ============================================================================
// Keywords
// ============================================================================

pub(super) fn kw_eval<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::eval::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Eval), ()).map(|token| token.with_value(pir::query::eval::Keyword))
}

pub(super) fn kw_typeof<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::check::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Check), ())
        .map(|token| token.with_value(pir::query::check::Keyword))
}

pub(super) fn kw_help<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::help::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Help), ()).map(|token| token.with_value(pir::query::help::Keyword))
}

// ============================================================================
// Query
// ============================================================================

/// parse help variable
/// ```ebnf
/// expression_variable := IDENTIFIER
/// ```
pub fn help_var<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::ExpressionName>>
where
    I: Tokens<'tokens>,
{
    variable()
        .map(|var| var.map(pir::ExpressionName))
        .labelled("expression_variable")
}

/// parse a query of a sandbox, ended by the next command or the end of input
/// ```ebnf
/// query :=
///   "#eval" expr
/// | "#check" expr
/// | "#help" expression_variable
/// ```
pub fn query<'tokens, I>() -> impl Parse<'tokens, I, pir::Query>
where
    I: Tokens<'tokens>,
{
    use pir::Query;

    choice((
        kw_eval()
            .then(expression().map(Box::new))
            .map(|(keyword, expr)| Query::Eval { keyword, expr }),
        kw_typeof()
            .then(expression().map(Box::new))
            .map(|(keyword, expr)| Query::Check { keyword, expr }),
        kw_help()
            .then(help_var().map(Box::new))
            .map(|(keyword, var)| Query::Help { keyword, var }),
    ))
    .labelled("query")
}
