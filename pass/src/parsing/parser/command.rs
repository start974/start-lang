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

fn kw_main<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::main::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Main, ()).map(|token| token.with_value(pir::command::main::Keyword))
}

fn kw_def<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::definition::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Def, ()).map(|token| token.with_value(pir::command::definition::Keyword))
}

fn kw_eval<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::eval::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Eval), ())
        .map(|token| token.with_value(pir::command::eval::Keyword))
}

fn kw_typeof<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::check::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Check), ())
        .map(|token| token.with_value(pir::command::check::Keyword))
}

fn kw_help<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::help::Keyword>>
where
    I: Tokens<'tokens>,
{
    kind(TokenKind::Query(Query::Help), ())
        .map(|token| token.with_value(pir::command::help::Keyword))
}

fn kw_type<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::command::ty::Keyword>>
where
    I: Tokens<'tokens>,
{
    keyword(Keyword::Type, ()).map(|token| token.with_value(pir::command::ty::Keyword))
}

// ===========================================================================
// Command
// ===========================================================================

/// parse what follows `main`: its type is the only `u8`
/// ```ebnf
/// main_definition := ":" "u8" ":=" expression
/// ```
pub fn main_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::definition::Main>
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
        .map(|(((colon, ty), eq_def), body)| pir::definition::Main {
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
pub fn main<'tokens, I>() -> impl Parse<'tokens, I, pir::command::Main>
where
    I: Tokens<'tokens>,
{
    kw_main()
        .then(main_definition().map(Box::new))
        .map(|(keyword, def)| pir::command::Main { keyword, def })
        .labelled("main")
}

/// parse a definition, ended by the next command or the end of input; `T` is
/// what holds it, a command of a sandbox or of a file of code
/// ```ebnf
/// definition :=
///   "def" expression_definition
/// | "type" type_definition
/// ```
pub fn definition<'tokens, I, T>() -> impl Parse<'tokens, I, T>
where
    I: Tokens<'tokens>,
    T: From<pir::command::Definition> + From<pir::command::Type>,
{
    use pir::command::{Definition, Type};

    choice((
        kw_def()
            .then(expression_definition().map(Box::new))
            .map(|(keyword, def)| Definition { keyword, def }.into()),
        kw_type()
            .then(type_definition().map(Box::new))
            .map(|(keyword, def)| Type { keyword, def }.into()),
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
pub fn query<'tokens, I>() -> impl Parse<'tokens, I, pir::Command>
where
    I: Tokens<'tokens>,
{
    use pir::command::{Check, Eval, Help};

    choice((
        kw_eval()
            .then(expression().map(Box::new))
            .map(|(keyword, expr)| Eval { keyword, expr }.into()),
        kw_typeof()
            .then(expression().map(Box::new))
            .map(|(keyword, expr)| Check { keyword, expr }.into()),
        kw_help()
            .then(help_var().map(Box::new))
            .map(|(keyword, var)| Help { keyword, var }.into()),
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
