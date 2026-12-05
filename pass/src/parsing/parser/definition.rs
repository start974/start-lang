//! The parsing of the definitions: `def` and `type`, and what they define.

use super::expression::{expression, pattern};
use super::ty::{ty, ty_var};
use super::{Parse, Tokens, keyword, symbol};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{Keyword, Symbol, Token};

// ============================================================================
// Keywords
// ============================================================================

pub(super) fn kw_def<'tokens, I>()
-> impl Parse<'tokens, I, Token<pir::definition::expression::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Def, ()).map(|token| token.with_value(pir::definition::expression::Keyword))
}

pub(super) fn kw_type<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::definition::ty::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Type, ()).map(|token| token.with_value(pir::definition::ty::Keyword))
}

// ============================================================================
// Definition
// ============================================================================

/// parse a definition, ended by the next command or the end of input
/// ```ebnf
/// definition :=
///   "def" expression_definition
/// | "type" type_definition
/// ```
pub fn definition<'tokens, I>() -> impl Parse<'tokens, I, pir::Definition>
where
    I: Tokens<'tokens>,
{
    use pir::Definition;

    choice((
        kw_def()
            .then(expression_definition().map(Box::new))
            .map(|(keyword, definition)| Definition::Expression {
                keyword,
                definition,
            }),
        kw_type()
            .then(type_definition().map(Box::new))
            .map(|(keyword, definition)| Definition::Type {
                keyword,
                definition,
            }),
    ))
    .labelled("definition")
}

/// parse expression definition
/// ```ebnf
/// expression_definition := expression_variable (":" type)? ":=" expression
/// ```
pub fn expression_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::ExpressionDefinition>
where
    I: Tokens<'tokens>,
{
    use pir::ExpressionDefinition;
    use pir::definition::TypedBy;

    let typed_by = {
        let colon = symbol(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
        colon.then(ty()).map(|(colon, ty)| TypedBy { colon, ty })
    };
    let eq_def = symbol(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    pattern()
        .then(typed_by.or_not())
        .then(eq_def)
        .then(expression())
        .map(
            |(((pattern, typed_by), eq_def), body)| ExpressionDefinition {
                pattern,
                typed_by,
                eq_def,
                body,
            },
        )
}

/// parse type definition
/// ```ebnf
/// type_definition := type_variable ":=" type
/// ```
pub fn type_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::TypeDefinition>
where
    I: Tokens<'tokens>,
{
    let eq_def = symbol(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    ty_var()
        .then(eq_def)
        .then(ty())
        .map(|((name, eq_def), ty)| pir::TypeDefinition { name, eq_def, ty })
}
