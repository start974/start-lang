//! `Parsing`: the `pir::File` of the tokens of a source, its errors read by
//! `Diagnostic`

use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use diagnostic::{Diagnostic as _, Message};
use ir::location::{FileKind, SourceId, Spanned as _};
use ir::pir;
use ir::token::TokenStream;
use pass::lexing::Lexing as _;
use pass::parsing::{Error, Parsing as _};

/// the commands of `text` parsed, and every parsing error
fn parse(text: &str) -> Partial<pir::File, Error> {
    text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
        .map_errors(pass::Error::from)
        .into_result()
        .unwrap_or_else(|_| panic!("lexing error in {text}"))
        .parse()
}

#[test]
fn whole_file() {
    let parsed = parse("def a := 1.\n#eval a.\n#eval (a : nat).");
    assert!(parsed.is_ok());
    assert_eq!(parsed.value.commands.len(), 3);
}

#[test]
fn the_file_with_errors_keeps_the_other_commands() {
    let parsed = parse("def := 1.\n#eval 2.");
    assert_eq!(parsed.errors.len(), 1);
    assert_eq!(parsed.value.commands.len(), 1);
}

#[test]
fn the_file_keeps_the_source_of_its_tokens_and_its_kind() {
    let source = SourceId::File("test.scod".into());
    let file = "def a := 1."
        .lex(source.clone(), FileKind::Code)
        .map_errors(pass::Error::from)
        .and_then(|tokens| tokens.parse());
    assert_eq!(
        (file.value.source, file.value.kind),
        (source, FileKind::Code)
    );
}

#[test]
fn empty_file() {
    let parsed = parse("  (* nothing *)  ");
    assert!(parsed.is_ok());
    assert!(parsed.value.commands.is_empty());
}

#[test]
fn every_broken_command_is_reported() {
    // `d.` and `def := 2.` are broken; parsing goes on after each one
    let parsed = parse("#eval 1.\nd.\n#eval 2.\ndef := 2.\n#eval 3.");
    assert_eq!(parsed.errors.len(), 2);
    for err in &parsed.errors {
        let recovery = shown(err.recovery());
        assert_eq!(
            recovery.as_deref(),
            Some("the command is skipped up to the next \".\"")
        );
    }
}

#[test]
fn broken_command_up_to_the_end() {
    let parsed = parse("#eval 1.\n#eval (2");
    assert_eq!(parsed.errors.len(), 1);
}

/// `msg` as written, none if it says nothing
fn shown(msg: Message) -> Option<String> {
    (!msg.is_nil()).then(|| Plain::default().message(&msg, Part::Text))
}

/// the text, expected and found of the only error of `text`
fn only_error(text: &str) -> [Option<String>; 3] {
    let parsed = parse(text);
    assert_eq!(parsed.errors.len(), 1, "{text}");
    let err = parsed.errors.into_iter().next().unwrap();
    [err.text(), err.expected(), err.found()].map(shown)
}

#[test]
fn a_keyword_is_never_a_name() {
    let [_, _, found] = only_error("#help nat.");
    assert_eq!(found.as_deref(), Some("KEYWORD \"nat\""));
    let [_, _, found] = only_error("def true := 1.");
    assert_eq!(found.as_deref(), Some("KEYWORD \"true\""));
}

#[test]
fn error_says_what_is_wrong_and_notes_expected_and_found() {
    assert_eq!(
        only_error("#eval 1 2."),
        [
            Some("unexpected token.".into()),
            Some("- \":\"\n- \".\"".into()),
            Some("NUMBER \"2\"".into()),
        ]
    );
    assert_eq!(
        only_error("#eval 1"),
        [
            Some("unexpected end of input.".into()),
            Some("- \":\"\n- \".\"".into()),
            Some("EOI".into()),
        ]
    );
}

/// the commands of `text`, which has no error
fn commands(text: &str) -> Vec<pir::CommandKind> {
    let parsed = parse(text);
    assert!(parsed.is_ok(), "errors in {text}");
    parsed
        .value
        .commands
        .into_iter()
        .map(|cmd| cmd.kind)
        .collect()
}

/// the expression of the only command of `text`, an `Eval`
fn eval(text: &str) -> pir::Expression {
    match commands(text).pop() {
        Some(pir::CommandKind::Eval { expr, .. }) => *expr,
        kind => panic!("not an Eval: {kind:?}"),
    }
}

#[test]
fn every_command_with_each_keyword() {
    use pir::CommandKind;
    let keywords: Vec<_> = commands(
        "def a := 1. type T := nat.
         #eval a. #check a. #help a.",
    )
    .into_iter()
    .map(|kind| match kind {
        CommandKind::ExpressionDefinition { keyword, .. } => format!("{:?}", keyword.value),
        CommandKind::TypeDefinition { keyword, .. } => format!("{:?}", keyword.value),
        CommandKind::Eval { keyword, .. } => format!("{:?}", keyword.value),
        CommandKind::TypeOf { keyword, .. } => format!("{:?}", keyword.value),
        CommandKind::Help { keyword, var } => format!("{:?} {}", keyword.value, var.value),
    })
    .collect();
    assert_eq!(keywords, ["Definition", "Type", "Eval", "Check", "Help a"]);
}

#[test]
fn constants() {
    use pir::{Constant, Expression};
    assert!(matches!(eval("#eval true."), Expression::Constant(Constant::Bool(b)) if b.value));
    assert!(matches!(
        eval("#eval 42."),
        Expression::Constant(Constant::Number(_))
    ));
    assert!(
        matches!(eval("#eval 'c'."), Expression::Constant(Constant::Character(c)) if c.value == 'c')
    );
    assert!(matches!(eval("#eval x."), Expression::Variable(x) if x.value == "x"));
}

#[test]
fn typed_expression_in_parentheses() {
    use pir::{Expression, Type};
    let Expression::Paren(paren) = eval("#eval (1 : nat).") else {
        panic!("not in parentheses")
    };
    let Expression::Typed { expr, ty, .. } = *paren.inner else {
        panic!("not typed")
    };
    assert!(matches!(*expr, Expression::Constant(_)));
    assert!(matches!(ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Nat));

    let Expression::Typed { ty, .. } = eval("#eval x : T.") else {
        panic!("not typed")
    };
    assert!(matches!(ty, Type::Variable(t) if t.value == "T"));
}

#[test]
fn definitions_with_their_types() {
    use pir::{CommandKind, Type};
    let mut kinds = commands("def a : bool := true. type T := char.").into_iter();
    let Some(CommandKind::ExpressionDefinition { def, .. }) = kinds.next() else {
        panic!("not an expression definition")
    };
    let typed_by = def.typed_by.expect("typed");
    assert!(matches!(typed_by.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Bool));
    let Some(CommandKind::TypeDefinition { def, .. }) = kinds.next() else {
        panic!("not a type definition")
    };
    assert_eq!(def.name.value, "T");
    assert!(matches!(def.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Char));
}

#[test]
fn a_command_or_a_character_found_with_its_token_name() {
    let [_, _, found] = only_error("#eval #check.");
    assert_eq!(found.as_deref(), Some("COMMAND \"#check\""));
    let [_, _, found] = only_error("#eval 1 'c'.");
    assert_eq!(found.as_deref(), Some("CHAR \"'c'\""));
}

#[test]
fn the_error_its_code_title_help_and_span() {
    let err = parse("#eval 1 'c'.").errors.into_iter().next().unwrap();
    let header = Plain::default().message(&err.title(), Part::Head);
    assert_eq!((err.code(), header.as_str()), (301, "Parsing error"));
    assert_eq!(
        shown(err.help()).as_deref(),
        Some("write one of the expected tokens here, or end the command before with \".\"")
    );
    // the token found
    let span = err.span();
    assert_eq!((span.start(), span.end()), (8, 11));
}

#[test]
fn tokens_without_end_of_input_give_an_empty_file() {
    let source = SourceId::File("test.snbx".into());
    let parsed = TokenStream::new(source.clone(), FileKind::Sandbox, Vec::new()).parse();
    assert_eq!(parsed.errors.len(), 1);
    let file = parsed.value;
    assert_eq!((file.source, file.kind), (source, FileKind::Sandbox));
    assert!(file.commands.is_empty() && file.end.is_none());
}
