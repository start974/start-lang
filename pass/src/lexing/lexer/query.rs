//! The queries of a sandbox: `#` and its name.

use super::name::identifier;
use super::{Lex, report};
use crate::lexing::error::Custom;
use chumsky::prelude::*;
use ir::token::Query;

// ============================================================================
// Query
// ============================================================================
/// lex a query of a sandbox, `#` then its name, one token; another name, or
/// none, is an error (`Custom::UnknownQuery`), the token skipped (`None`)
pub fn query<'src>() -> impl Lex<'src, Option<Query>> {
    just('#')
        .ignore_then(identifier().or_not())
        .validate(|name, e, emitter| {
            let query = name.as_deref().and_then(Query::named);
            if query.is_none() {
                report(emitter, e.span(), Custom::UnknownQuery);
            }
            query
        })
        .labelled("QUERY")
}
