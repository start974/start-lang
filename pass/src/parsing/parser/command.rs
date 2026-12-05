use super::expression::{expression, expression_definition};
use super::ty::type_definition;
use super::{Parse, Tokens, keyword, kind, symbol, variable};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{Keyword, Query, Symbol, Token, TokenKind};

// ===========================================================================
// Help
// ===========================================================================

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

// ===========================================================================
// Keywords
// ===========================================================================

fn kw_main<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::definition::main::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Main, ()).map(|token| token.with_value(pir::definition::main::Keyword))
}

fn kw_def<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::definition::expression::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Def, ()).map(|token| token.with_value(pir::definition::expression::Keyword))
}

fn kw_eval<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::eval::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Eval), ()).map(|token| token.with_value(pir::query::eval::Keyword))
}

fn kw_typeof<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::check::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Check), ())
        .map(|token| token.with_value(pir::query::check::Keyword))
}

fn kw_help<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::query::help::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Help), ()).map(|token| token.with_value(pir::query::help::Keyword))
}

fn kw_type<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::definition::ty::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Type, ()).map(|token| token.with_value(pir::definition::ty::Keyword))
}

// ===========================================================================
// Command
// ===========================================================================

/// parse what follows `main`: its type is the only `u8`
/// ```ebnf
/// main_definition := ":" "u8" ":=" expression
/// ```
pub fn main_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::MainDefinition>
where
    I: Tokens<'tokens>,
{
    let colon = symbol(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
    let u8 = select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::U8), ..} =>
            token.with_value(pir::ty::Unsigned::U8.into()),
    }
    .labelled("\"u8\"");
    let eq_def = symbol(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    colon
        .then(u8)
        .then(eq_def)
        .then(expression())
        .map(|(((colon, ty), eq_def), body)| pir::MainDefinition {
            colon,
            ty,
            eq_def,
            body,
        })
}

/// parse the `main`, ended by the next command or the end of input
/// ```ebnf
/// main := "main" main_definition
/// ```
pub fn main<'tokens, I>() -> impl Parse<'tokens, I, pir::Main>
where
    I: Tokens<'tokens>,
{
    kw_main()
        .then(main_definition().map(Box::new))
        .map(|(keyword, def)| pir::Main { keyword, def })
        .labelled("main")
}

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

/// the keyword that starts a command, of a sandbox or of a file of code
pub fn starts_command<'tokens, I>() -> impl Parse<'tokens, I, ()>
where
    I: Tokens<'tokens>,
{
    choice((
        kw_def().ignored(),
        kw_main().ignored(),
        kw_type().ignored(),
        kw_eval().ignored(),
        kw_typeof().ignored(),
        kw_help().ignored(),
    ))
}
