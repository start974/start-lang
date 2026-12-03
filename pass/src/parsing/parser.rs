use chumsky::input::ValueInput;
use chumsky::prelude::*;
use ir::location::SourceId;
use ir::token::{self, Keyword, Symbol, Token, TokenKind};

use ir::pir;

/// parser state of chumsky: errors are `Rich` errors on tokens
pub type Extra<'a> = chumsky::extra::Err<chumsky::error::Rich<'a, &'a Token<TokenKind>>>;

// ===========================================================================
// Operator
// ===========================================================================
pub fn operator<'tokens, I, Op>(
    op: Symbol,
    res: Op,
) -> impl Parser<'tokens, I, Token<Op>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
    Op: Clone,
{
    any()
        .filter(move |token: &&Token<TokenKind>| token.value == TokenKind::Symbol(op))
        .map(move |token| token.with_value(res.clone()))
}

// ===========================================================================
// Pattern
// ===========================================================================

/// parse the var defined
/// ```ebnf
/// expression_variable := IDENTIFIER
/// ```
pub fn pattern<'tokens, I>() -> impl Parser<'tokens, I, pir::Pattern, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let variable = variable().map(|var| pir::Pattern::Variable(var.map(pir::DefinitionName)));

    variable.labelled("expression_variable")
}

// ===========================================================================
// Expression
// ===========================================================================

/// parse boolean
/// ```ebnf
/// boolean := "true" | "false"
/// ```
pub fn boolean<'tokens, I>() -> impl Parser<'tokens, I, Token<bool>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token { value: TokenKind::Keyword(Keyword::True), ..} =>
            token.with_value(true),
        token @ &Token { value: TokenKind::Keyword(Keyword::False), ..} =>
            token.with_value(false)
    }
    .labelled("boolean")
}

/// parse number
/// ```ebnf
/// number := NUMBER
/// ```
pub fn number<'tokens, I>() -> impl Parser<'tokens, I, Token<token::Number>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {token @ &Token { value: TokenKind::Number(ref n), ..} =>
        token.with_value(n.clone())
    }
    .labelled("number")
}

/// parse decimal
/// ```ebnf
/// decimal := DECIMAL
/// ```
pub fn decimal<'tokens, I>() -> impl Parser<'tokens, I, Token<token::Decimal>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {token @ &Token { value: TokenKind::Decimal(ref d), ..} =>
        token.with_value(d.clone())
    }
    .labelled("decimal")
}

/// parse character
/// ```ebnf
/// character := CHAR
/// ```
pub fn character<'tokens, I>() -> impl Parser<'tokens, I, Token<char>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {token @ &Token { value: TokenKind::Character(ref c), ..} =>
        token.with_value(*c)
    }
    .labelled("character")
}

/// parse constant
/// ```ebnf
/// constant :=
///   boolean
/// | number
/// | decimal
/// | character
/// ```
pub fn constant<'tokens, I>() -> impl Parser<'tokens, I, Token<pir::Constant>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::expression::constant::Constant;
    choice((
        boolean().map(|token| token.map(Constant::from)),
        number().map(|token| token.map(Constant::from)),
        decimal().map(|token| token.map(Constant::from)),
        character().map(|token| token.map(Constant::from)),
    ))
    .labelled("constant")
}

/// parse variable
/// ```ebnf
/// variable := IDENTIFIER
/// ```
pub fn variable<'tokens, I>() -> impl Parser<'tokens, I, Token<String>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {token @ &Token { value: TokenKind::Identifier(ref s), ..} =>
            token.with_value(s.clone())
    }
}

/// parse expression@0
/// ```ebnf
/// expression@0 :=
///   constant
/// | variable
/// | "(" expression ")"
/// ```
fn expression0<'tokens, I>(
    expr: impl Parser<'tokens, I, pir::Expression, Extra<'tokens>>,
) -> impl Parser<'tokens, I, pir::Expression, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::Expression;
    use pir::expression::parenthesis::Paren;

    let constant = constant().map(Expression::Constant);
    let variable = variable().map(|var| Expression::Variable(var.map(pir::ExpressionName)));
    let parens = {
        let l_paren =
            operator(Symbol::LParen, pir::expression::parenthesis::LParen).labelled("\"(\"");
        let r_paren =
            operator(Symbol::RParen, pir::expression::parenthesis::RParen).labelled("\")\"");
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
    choice((constant, variable, parens))
}

/// parse expression@1
/// ```ebnf
/// expression@1 :=
///   expression@0 ":" type
/// | expression@0
/// ```
fn expression1<'tokens, I>(
    expr0: impl Parser<'tokens, I, pir::Expression, Extra<'tokens>> + Clone,
) -> impl Parser<'tokens, I, pir::Expression, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let colon = operator(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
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
pub fn expression<'tokens, I>() -> impl Parser<'tokens, I, pir::Expression, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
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
pub fn expression_definition<'tokens, I>()
-> impl Parser<'tokens, I, pir::definition::Expression, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::definition::{Expression, TypedBy};

    let typed_by = {
        let colon = operator(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
        colon.then(ty()).map(|(colon, ty)| TypedBy { colon, ty })
    };
    let eq_def = operator(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    pattern()
        .then(typed_by.or_not())
        .then(eq_def)
        .then(expression())
        .map(|(((pattern, typed_by), eq_def), body)| Expression {
            pattern,
            typed_by,
            eq_def,
            body,
        })
}

// ===========================================================================
// Type
// ===========================================================================
/// parse type variable
/// ```ebnf
/// type_variable := IDENTIFIER
/// ```
pub fn ty_var<'tokens, I>() -> impl Parser<'tokens, I, Token<pir::TypeName>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    variable()
        .map(|var| var.map(pir::TypeName))
        .labelled("type_variable")
}

/// parse type builtin
/// ```ebnf
/// type_builtin :=
///   "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
/// | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
/// | "f32" | "f64"
/// | "bool" | "char"
/// ```
pub fn ty_builtin<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::ty::BuiltinType>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token { value: TokenKind::Keyword(Keyword::I8), ..} =>
            token.with_value(pir::ty::Signed::I8.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::I16), ..} =>
            token.with_value(pir::ty::Signed::I16.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::I32), ..} =>
            token.with_value(pir::ty::Signed::I32.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::I64), ..} =>
            token.with_value(pir::ty::Signed::I64.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::I128), ..} =>
            token.with_value(pir::ty::Signed::I128.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::Isize), ..} =>
            token.with_value(pir::ty::Signed::Isize.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::U8), ..} =>
            token.with_value(pir::ty::Unsigned::U8.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::U16), ..} =>
            token.with_value(pir::ty::Unsigned::U16.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::U32), ..} =>
            token.with_value(pir::ty::Unsigned::U32.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::U64), ..} =>
            token.with_value(pir::ty::Unsigned::U64.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::U128), ..} =>
            token.with_value(pir::ty::Unsigned::U128.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::Usize), ..} =>
            token.with_value(pir::ty::Unsigned::Usize.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::F32), ..} =>
            token.with_value(pir::ty::Float::F32.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::F64), ..} =>
            token.with_value(pir::ty::Float::F64.into()),

        token @ &Token { value: TokenKind::Keyword(Keyword::Bool), ..} =>
            token.with_value(pir::ty::BuiltinType::Bool),

        token @ &Token { value: TokenKind::Keyword(Keyword::Char), ..} =>
            token.with_value(pir::ty::BuiltinType::Char),
    }
    .labelled("type_builtin")
}

/// parse type
/// ```ebnf
/// type := type_builtin | type_variable
/// ```
pub fn ty<'tokens, I>() -> impl Parser<'tokens, I, pir::Type, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let builtin = ty_builtin().map(pir::Type::Builtin);
    let var = ty_var().map(pir::Type::Variable);

    choice((builtin, var)).labelled("type")
}

/// parse type definition
/// ```ebnf
/// type_definition := type_variable ":=" type
/// ```
pub fn type_definition<'tokens, I>()
-> impl Parser<'tokens, I, pir::definition::Type, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let eq_def = operator(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    ty_var()
        .then(eq_def)
        .then(ty())
        .map(|((name, eq_def), ty)| pir::definition::Type { name, eq_def, ty })
}

// ===========================================================================
// Help
// ===========================================================================
/// parse help variable
/// ```ebnf
/// expression_variable := IDENTIFIER
/// ```
pub fn help_var<'tokens, I>() -> impl Parser<'tokens, I, Token<pir::ExpressionName>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    variable()
        .map(|var| var.map(pir::ExpressionName))
        .labelled("expression_variable")
}
// ===========================================================================
// Command
// ===========================================================================

fn kw_main<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::main::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::Main), ..} =>
            token.with_value(pir::command::main::Keyword),
    }
}

fn kw_def<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::definition::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::Def), ..} =>
            token.with_value(pir::command::definition::Keyword),
    }
}

fn kw_eval<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::eval::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Symbol(Symbol::Eval), ..} =>
            token.with_value(pir::command::eval::Keyword),
    }
}

fn kw_typeof<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::check::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Symbol(Symbol::Check), ..} =>
            token.with_value(pir::command::check::Keyword),
    }
}

fn kw_help<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::help::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Symbol(Symbol::Help), ..} =>
            token.with_value(pir::command::help::Keyword),
    }
}

fn kw_type<'tokens, I>() -> impl Parser<'tokens, I, Token<pir::command::ty::Keyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::Type), ..} =>
            token.with_value(pir::command::ty::Keyword),
    }
}

/// parse what follows `main`: its type is the only `u8`
/// ```ebnf
/// main_definition := ":" "u8" ":=" expression
/// ```
pub fn main_definition<'tokens, I>()
-> impl Parser<'tokens, I, pir::definition::Main, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let colon = operator(Symbol::Colon, pir::expression::Colon).labelled("\":\"");
    let u8 = select! {
        token @ &Token {value: TokenKind::Keyword(Keyword::U8), ..} =>
            token.with_value(pir::ty::Unsigned::U8.into()),
    }
    .labelled("\"u8\"");
    let eq_def = operator(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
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
pub fn main<'tokens, I>() -> impl Parser<'tokens, I, pir::command::Main, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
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
pub fn definition<'tokens, I, T>() -> impl Parser<'tokens, I, T, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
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

/// parse a command of a sandbox, ended by the next command or the end of input
/// ```ebnf
/// command :=
///   "#eval" expr
/// | "#check" expr
/// | "#help" expression_variable
/// ```
pub fn command<'tokens, I>() -> impl Parser<'tokens, I, pir::Command, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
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
    .labelled("command")
}

// ===========================================================================
// End of input
// ===========================================================================

/// parse end of input
pub fn end_of_input<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::file::EndOfInput>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::file::EndOfInput;
    select! {token @ &Token { value: TokenKind::EndOfInput, ..} =>
        token.with_value(EndOfInput)
    }
    .labelled("EOI")
}

// ===========================================================================
// File
// ===========================================================================

/// the items of a file, up to its end; a broken item is skipped up to the next
/// command keyword or the end of input (its error is recorded) and parsing
/// goes on with the next item
fn items<'tokens, I, O>(
    item: impl Parser<'tokens, I, O, Extra<'tokens>>,
) -> impl Parser<'tokens, I, (Vec<O>, Token<pir::file::EndOfInput>), Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    // where the next command starts (not consumed)
    let next = choice((
        kw_def().ignored(),
        kw_main().ignored(),
        kw_type().ignored(),
        kw_eval().ignored(),
        kw_typeof().ignored(),
        kw_help().ignored(),
        end_of_input().ignored(),
    ))
    .rewind();
    // the broken item is skipped from its first token (its own keyword would
    // end the skip at once), up to the next command
    let skipped = any()
        .ignored()
        .then(any().and_is(next.not()).repeated())
        .map(|_| None);
    // an item is only tried before the end of input
    end_of_input()
        .not()
        .ignore_then(item.map(Some).recover_with(via_parser(skipped)))
        .repeated()
        .collect::<Vec<_>>()
        .map(|items| items.into_iter().flatten().collect())
        .then(end_of_input())
}

/// parse a whole sandbox: its commands and its definitions, in any order
/// ```ebnf
/// file_sandbox := (command | definition)* EOI
/// ```
pub fn file_sandbox<'tokens, I>(
    source: SourceId,
) -> impl Parser<'tokens, I, pir::File, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let item = choice((command(), definition()));
    items(item).map(move |(commands, end)| {
        pir::file::Sandbox {
            source: source.clone(),
            commands,
            end: Some(end),
        }
        .into()
    })
}

/// parse a whole file of code: its definitions and its `main`, in any order
/// (a `main` after the first one is an error of the lowering)
/// ```ebnf
/// file_code := (definition | main)* EOI
/// ```
pub fn file_code<'tokens, I>(source: SourceId) -> impl Parser<'tokens, I, pir::File, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let item = choice((main().map(Into::into), definition()));
    items(item).map(move |(commands, end)| {
        pir::file::Code {
            source: source.clone(),
            commands,
            end: Some(end),
        }
        .into()
    })
}
