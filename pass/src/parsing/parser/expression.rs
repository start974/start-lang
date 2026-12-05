use super::literal::literal;
use super::ty::ty;
use super::{Parse, Tokens, symbol, variable};
use chumsky::prelude::*;
use ir::pir;
use ir::token::Symbol;

// ===========================================================================
// Pattern
// ===========================================================================

/// parse the var defined
/// ```ebnf
/// expression_variable := IDENTIFIER
/// ```
pub fn pattern<'tokens, I>() -> impl Parse<'tokens, I, pir::Pattern>
where
    I: Tokens<'tokens>,
{
    let variable = variable().map(|var| pir::Pattern::Variable(var.map(pir::DefinitionName)));

    variable.labelled("expression_variable")
}

// ===========================================================================
// Expression
// ===========================================================================

/// parse expression@0
/// ```ebnf
/// expression@0 :=
///   literal
/// | variable
/// | "(" expression ")"
/// ```
fn expression0<'tokens, I>(
    expr: impl Parse<'tokens, I, pir::Expression>,
) -> impl Parse<'tokens, I, pir::Expression>
where
    I: Tokens<'tokens>,
{
    use pir::Expression;
    use pir::expression::parenthesis::Paren;

    let literal = literal().map(Expression::Literal);
    let variable = variable().map(|var| Expression::Variable(var.map(pir::ExpressionName)));
    let parens = {
        let l_paren =
            symbol(Symbol::LParen, pir::expression::parenthesis::LParen).labelled("\"(\"");
        let r_paren =
            symbol(Symbol::RParen, pir::expression::parenthesis::RParen).labelled("\")\"");
        l_paren
            .then(expr.map(Box::new))
            .then(r_paren)
            .map(|((l_paren, inner), r_paren)| Paren {
                l_paren,
                inner,
                r_paren,
            })
            .map(Expression::Paren)
    };
    choice((literal, variable, parens))
}

/// parse expression@1
/// ```ebnf
/// expression@1 :=
///   expression@0 ":" type
/// | expression@0
/// ```
fn expression1<'tokens, I>(
    expr0: impl Parse<'tokens, I, pir::Expression> + Clone,
) -> impl Parse<'tokens, I, pir::Expression>
where
    I: Tokens<'tokens>,
{
    let colon = symbol(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
    let type_restriction = (expr0.clone())
        .then(colon)
        .then(ty())
        .map(|((expr, colon), ty)| pir::Expression::Typed {
            expr: Box::new(expr),
            colon,
            ty,
        });

    choice((type_restriction, expr0))
}

/// parse expression
/// ```ebnf
/// expression := expression@1
/// ```
pub fn expression<'tokens, I>() -> impl Parse<'tokens, I, pir::Expression>
where
    I: Tokens<'tokens>,
{
    recursive(move |expr| {
        let expr0 = expression0(expr.clone()).boxed();
        expression1(expr0).boxed()
    })
    .labelled("expression")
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
