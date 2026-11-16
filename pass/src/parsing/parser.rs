use chumsky::input::ValueInput;
use chumsky::prelude::*;
use ir::location::{FileKind, SourceId};
use ir::token::{Operator, Token, TokenKind};

use ir::pir;

/// parser state of chumsky: errors are `Rich` errors on tokens
pub type Extra<'a> = chumsky::extra::Err<chumsky::error::Rich<'a, &'a Token<TokenKind>>>;

// ===========================================================================
// Operator
// ===========================================================================
pub fn operator<'tokens, I, Op>(
    op: Operator,
    res: Op,
) -> impl Parser<'tokens, I, Token<Op>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
    Op: Clone,
{
    select! {token @ &Token { value: TokenKind::Operator(ref token_op), ..} if token_op == &op =>
            token.with_value(res.clone())
    }
}

// ===========================================================================
// Pattern
// ===========================================================================

/// parse pattern
/// ```ebnf
/// pattern :=
/// | IDENTIFIER
/// ```
pub fn pattern<'tokens, I>() -> impl Parser<'tokens, I, pir::Pattern, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let variable = variable().map(pir::Pattern::from);

    variable.labelled("pattern")
}

// ===========================================================================
// Expression
// ===========================================================================

/// parse constant
/// ```ebnf
/// constant :=
/// | "true" | "false"
/// | NUMBER
/// | CHAR
/// ```
pub fn constant<'tokens, I>() -> impl Parser<'tokens, I, pir::Constant, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::expression::constant::Constant;
    let number = select! {token @ &Token { value: TokenKind::Number(ref n), ..} =>
            token.with_value(n.clone())
    }
    .map(Constant::from);

    let builtin = select! {
        token @ &Token { value: TokenKind::Identifier(ref b), ..} if b == "true" =>
            token.with_value(true),
        token @ &Token { value: TokenKind::Identifier(ref b), ..} if b == "false" =>
            token.with_value(false)
    }
    .map(Constant::from);

    let character = select! {token @ &Token { value: TokenKind::Character(ref c), ..} =>
        token.with_value(*c)
    }
    .map(Constant::from);

    choice((builtin, number, character)).labelled("constant")
}

/// parse variable
/// ```ebnf
/// variable := IDENTIFIER
/// ```
pub fn variable<'tokens, I>() -> impl Parser<'tokens, I, pir::Variable, Extra<'tokens>>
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
/// | constant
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
    let variable = variable().map(Expression::Variable);
    let parens = {
        let l_paren = operator(Operator::LParen, pir::operator::LParen).labelled("\"(\"");
        let r_paren = operator(Operator::RParen, pir::operator::RParen).labelled("\")\"");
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
/// | expression@0 ":" type
/// | expression@0
/// ```
fn expression1<'tokens, I>(
    expr0: impl Parser<'tokens, I, pir::Expression, Extra<'tokens>> + Clone,
) -> impl Parser<'tokens, I, pir::Expression, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let colon = operator(Operator::Colon, pir::operator::Colon).labelled("\":\"");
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
/// expr_def := pattern (":" type)? ":=" expression
/// ```
pub fn expr_def<'tokens, I>() -> impl Parser<'tokens, I, pir::ExpressionDefinition, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::expression::definition::{ExpressionDefinition, TypedBy};

    let typed_by = {
        let colon = operator(Operator::Colon, pir::operator::Colon).labelled("\":\"");
        colon.then(ty()).map(|(colon, ty)| TypedBy { colon, ty })
    };
    let eq_def = operator(Operator::EqDef, pir::operator::EqDef).labelled("\":=\"");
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

// ===========================================================================
// Type
// ===========================================================================
/// parse type variable
/// ```ebnf
/// type_var := IDENTIFIER
/// ```
pub fn ty_var<'tokens, I>() -> impl Parser<'tokens, I, pir::Variable, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    variable().labelled("type_var")
}

/// parse type builtin
/// ```ebnf
/// type_builtin := "nat" | "bool" | "char"
/// ```
pub fn ty_builtin<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::ty::BuiltinType>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    select! {
        token @ &Token { value: TokenKind::Identifier(ref s), ..} if s == "nat" =>
            token.with_value(pir::ty::BuiltinType::Nat),

        token @ &Token { value: TokenKind::Identifier(ref s), ..} if s == "bool" =>
            token.with_value(pir::ty::BuiltinType::Bool),

        token @ &Token { value: TokenKind::Identifier(ref s), ..} if s == "char" =>
            token.with_value(pir::ty::BuiltinType::Char),
    }
    .labelled("type_builtin")
}

/// parse type
/// ```ebnf
/// type :=
/// | type_builtin
/// | type_var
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
/// type_def := type_var ":=" type
/// ```
pub fn type_def<'tokens, I>() -> impl Parser<'tokens, I, pir::TypeDefinition, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let eq_def = operator(Operator::EqDef, pir::operator::EqDef).labelled("\":=\"");
    ty_var()
        .then(eq_def)
        .then(ty())
        .map(|((name, eq_def), ty)| pir::TypeDefinition { name, eq_def, ty })
}

// ===========================================================================
// Help
// ===========================================================================
/// parse help variable
/// ```ebnf
/// help_var := IDENTIFIER
/// ```
pub fn help_var<'tokens, I>() -> impl Parser<'tokens, I, pir::Variable, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    variable().labelled("help_var")
}
// ===========================================================================
// Command
// ===========================================================================

fn kw_def<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::keyword::DefinitionKeyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::keyword::DefinitionKeyword;
    select! {
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Def" =>
            token.with_value(DefinitionKeyword::Def),
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Definition" =>
            token.with_value(DefinitionKeyword::Definition),
    }
}

fn kw_eval<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::keyword::EvalKeyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::keyword::EvalKeyword;
    select! {
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Eval" =>
            token.with_value(EvalKeyword::Eval),
        token @ &Token {value: TokenKind::Operator(Operator::Eval), ..} =>
            token.with_value(EvalKeyword::EvalOp)
    }
}

fn kw_typeof<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::keyword::TypeOfKeyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::keyword::TypeOfKeyword;
    select! {
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "TypeOf" =>
            token.with_value(TypeOfKeyword::TypeOf),
        token @ &Token {value: TokenKind::Operator(Operator::TypeOf), ..} =>
            token.with_value(TypeOfKeyword::TypeOfOp),
    }
}

fn kw_help<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::keyword::HelpKeyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::keyword::HelpKeyword;
    select! {
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Help" =>
            token.with_value(HelpKeyword::Help),
        token @ &Token {value: TokenKind::Operator(Operator::Help), ..} =>
            token.with_value(HelpKeyword::HelpOp),
    }
}

fn kw_type<'tokens, I>()
-> impl Parser<'tokens, I, Token<pir::command::keyword::TypeKeyword>, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::keyword::TypeKeyword;
    select! {
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Type" =>
            token.with_value(TypeKeyword::Type),
        token @ &Token {value: TokenKind::Identifier(ref id), ..} if id == "Ty" =>
            token.with_value(TypeKeyword::Ty),
    }
}

/// parse command
/// ```ebnf
/// cmd_kind :=
/// | kw_def expr_def
/// | kw_type type_def
/// | kw_eval expr
/// | kw_typeof expr
/// | kw_help help_var
/// ```
pub fn cmd_kind<'tokens, I>() -> impl Parser<'tokens, I, pir::CommandKind, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    use pir::command::CommandKind;

    choice((
        kw_def()
            .then(expr_def().map(Box::new))
            .map(|(keyword, def)| CommandKind::ExpressionDefinition { keyword, def }),
        kw_type()
            .then(type_def())
            .map(|(keyword, def)| CommandKind::TypeDefinition { keyword, def }),
        kw_eval()
            .then(expression())
            .map(|(keyword, expr)| CommandKind::Eval { keyword, expr }),
        kw_typeof()
            .then(expression())
            .map(|(keyword, expr)| CommandKind::TypeOf { keyword, expr }),
        kw_help()
            .then(help_var())
            .map(|(keyword, var)| CommandKind::Help { keyword, var }),
    ))
}

/// parse command with dot
/// ```ebnf
/// command := cmd_kind "."
/// ```
pub fn command<'tokens, I>() -> impl Parser<'tokens, I, pir::Command, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let dot = operator(Operator::Dot, pir::operator::Dot).labelled("\".\"");
    cmd_kind()
        .then(dot)
        .map(|(kind, dot)| pir::Command { kind, dot })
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

/// parse a whole file; a broken command is skipped up to the next `.` (its
/// error is recorded) and parsing goes on with the next command
/// ```ebnf
/// file := command* EOI
/// ```
pub fn file<'tokens, I>(
    source: SourceId,
    kind: FileKind,
) -> impl Parser<'tokens, I, pir::File, Extra<'tokens>>
where
    I: ValueInput<'tokens, Token = &'tokens Token<TokenKind>, Span = SimpleSpan>,
{
    let dot = operator(Operator::Dot, pir::operator::Dot).ignored();
    // a command is only tried before the end of input, so the recovery always
    // skips something
    let command = end_of_input()
        .not()
        .ignore_then(command().map(Some).recover_with(skip_until(
            any().ignored(),
            dot.or(end_of_input().ignored().rewind()),
            || None,
        )));
    command
        .repeated()
        .collect::<Vec<_>>()
        .then(end_of_input())
        .map(move |(commands, end)| pir::File {
            source: source.clone(),
            kind,
            commands: commands.into_iter().flatten().collect(),
            end: Some(end),
        })
}
