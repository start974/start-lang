//! `Parsing`: the `pir::File` of the tokens of a source, its errors read by
//! `Diagnostic`

use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use diagnostic::{Diagnostic as _, Message};
use ir::builtin::Integer;
use ir::location::{FileKind, SourceId, Spanned as _};
use ir::pir;
use ir::token::TokenStream;
use pass::lexing::Lexing as _;
use pass::parsing::{Error, Parsing as _};

/// the commands of `text` parsed, and every parsing error
fn parse(text: &str) -> Partial<pir::File, Error> {
    Result::from(text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox))
        .unwrap_or_else(|_| panic!("lexing error in {text}"))
        .parse()
}

/// `text` of a file of code parsed, and every parsing error
fn parse_code(text: &str) -> Partial<pir::File, Error> {
    Result::from(text.lex(SourceId::File("test.scod".into()), FileKind::Code))
        .unwrap_or_else(|_| panic!("lexing error in {text}"))
        .parse()
}

/// the sandbox of `file`
fn sandbox(file: pir::File) -> pir::FileSandbox {
    match file {
        pir::File::Sandbox(file) => file,
        pir::File::Code(_) => panic!("a sandbox"),
    }
}

/// the file of code of `file`
fn code(file: pir::File) -> pir::FileCode {
    match file {
        pir::File::Code(file) => file,
        pir::File::Sandbox(_) => panic!("a file of code"),
    }
}

#[test]
fn whole_file() {
    let parsed = parse("def a := 1\n#eval a\n#eval (a : u8)");
    assert!(parsed.is_ok());
    let file = sandbox(parsed.get());
    assert_eq!(file.commands.len(), 3);
}

#[test]
fn the_file_with_errors_keeps_the_other_commands() {
    let parsed = parse("def := 1\n#eval 2");
    let (file, errors): (_, Vec<_>) = parsed.into();
    assert_eq!(errors.len(), 1);
    assert_eq!(sandbox(file).commands.len(), 1);
}

#[test]
fn the_file_keeps_the_source_of_its_tokens_and_its_kind() {
    let source = SourceId::File("test.scod".into());
    let tokens = "def a := 1".lex(source.clone(), FileKind::Code).get();
    let file = tokens.parse().get();
    assert_eq!(
        (file.source().clone(), file.kind()),
        (source, FileKind::Code)
    );
}

#[test]
fn empty_file() {
    let parsed = parse("  (* nothing *)  ");
    assert!(parsed.is_ok());
    assert!(sandbox(parsed.get()).commands.is_empty());
}

#[test]
fn every_broken_command_is_reported() {
    // `d` and `def := 2` are broken; parsing goes on after each one
    let parsed = parse("#eval 1\nd\n#eval 2\ndef := 2\n#eval 3");
    let errors = Vec::from(parsed);
    assert_eq!(errors.len(), 2);
    for err in &errors {
        let recovery = shown(err.recovery());
        assert_eq!(
            recovery.as_deref(),
            Some("the command is skipped up to the next command")
        );
    }
}

#[test]
fn broken_command_up_to_the_end() {
    let parsed = parse("#eval 1\n#eval (2");
    assert_eq!(Vec::from(parsed).len(), 1);
}

/// `msg` as written, none if it says nothing
fn shown(msg: Message) -> Option<String> {
    (!msg.is_nil()).then(|| Plain::default().message(&msg, Part::Text))
}

/// the text, expected and found of the only error of `text`
fn only_error(text: &str) -> [Option<String>; 3] {
    let parsed = parse(text);
    let errors = Vec::from(parsed);
    assert_eq!(errors.len(), 1, "{text}");
    let err = errors.into_iter().next().unwrap();
    [err.text(), err.expected(), err.found()].map(shown)
}

#[test]
fn a_keyword_is_never_a_name() {
    let [_, _, found] = only_error("#help u8");
    assert_eq!(found.as_deref(), Some("KEYWORD \"u8\""));
    let [_, _, found] = only_error("def true := 1");
    assert_eq!(found.as_deref(), Some("KEYWORD \"true\""));
}

#[test]
fn error_says_what_is_wrong_and_notes_expected_and_found() {
    assert_eq!(
        only_error("#eval 1 2"),
        [
            Some("unexpected token.".into()),
            Some("- \":\"\n- query\n- definition".into()),
            Some("NUMBER \"2\"".into()),
        ]
    );
    assert_eq!(
        only_error("#eval (1"),
        [
            Some("unexpected end of input.".into()),
            Some("- \":\"\n- \")\"".into()),
            Some("EOI".into()),
        ]
    );
}

/// the commands of `text`, which has no error
fn commands(text: &str) -> Vec<pir::Command> {
    let parsed = parse(text);
    assert!(parsed.is_ok(), "errors in {text}");
    sandbox(parsed.get()).commands
}

/// the expression of the only command of `text`, an `Eval`
fn eval(text: &str) -> pir::Expression {
    match commands(text).pop() {
        Some(pir::Command::Query(pir::Query::Eval { expr, .. })) => *expr,
        kind => panic!("not an Eval: {kind:?}"),
    }
}

#[test]
fn every_command_with_each_keyword() {
    use pir::{Command, Definition, Query};
    let keywords: Vec<_> = commands(
        "def a := 1 type T := u8
         #eval a #check a #help a",
    )
    .into_iter()
    .map(|kind| match kind {
        Command::Definition(Definition::Expression { .. }) => "Definition".to_string(),
        Command::Definition(Definition::Type { .. }) => "Type".to_string(),
        Command::Query(Query::Eval { .. }) => "Eval".to_string(),
        Command::Query(Query::Check { .. }) => "Check".to_string(),
        Command::Query(Query::Help { var, .. }) => format!("Help {}", &*var.value),
    })
    .collect();
    assert_eq!(keywords, ["Definition", "Type", "Eval", "Check", "Help a"]);
}

#[test]
fn main_is_u8_only() {
    assert!(parse_code("main : u8 := 0").is_ok());
    for text in ["main := 0", "main : u16 := 0", "main : T := 0", "main : u8"] {
        assert!(!parse_code(text).is_ok(), "{text}");
    }
}

#[test]
fn a_file_of_code_has_its_definitions_and_its_mains() {
    use pir::Definition;
    use pir::file::code::Command;
    // the mains are commands as the others: a second one is for the lowering
    let parsed = parse_code("def a := 1\nmain : u8 := a\ntype T := u8\nmain : u8 := 2");
    assert!(parsed.is_ok());
    let kinds: Vec<_> = (code(parsed.get()).commands.iter())
        .map(|command| match command {
            Command::Definition(Definition::Expression { .. }) => "def",
            Command::Definition(Definition::Type { .. }) => "type",
            Command::Main(_) => "main",
        })
        .collect();
    assert_eq!(kinds, ["def", "main", "type", "main"]);
}

#[test]
fn a_command_in_a_file_of_code_is_an_error_left_out() {
    let (file, errors): (_, Vec<_>) = parse_code("def x := 1\n#eval x\n#help x").into();
    assert_eq!(errors.len(), 2);
    assert_eq!(code(file).commands.len(), 1);
    let span = errors[0].span();
    assert_eq!((span.start(), span.end()), (11, 16));
}

#[test]
fn a_main_in_a_sandbox_is_an_error_left_out() {
    let (file, errors): (_, Vec<_>) = parse("def a := 1\nmain : u8 := 0").into();
    assert_eq!(errors.len(), 1);
    assert_eq!(sandbox(file).commands.len(), 1);
}

#[test]
fn literals() {
    use pir::{Expression, Literal};
    assert!(
        matches!(eval("#eval true"), Expression::Literal(c) if matches!(&c.value, Literal::Bool(b) if *b))
    );
    assert!(matches!(
        eval("#eval 42"),
        Expression::Literal(c) if matches!(c.value, Literal::Number(_))
    ));
    assert!(
        matches!(eval("#eval 'c'"), Expression::Literal(c) if matches!(&c.value, Literal::Character(c) if *c == 'c'))
    );
    assert!(matches!(eval("#eval x"), Expression::Variable(x) if &*x.value == "x"));
}

#[test]
fn typed_expression_in_parentheses() {
    use pir::{Expression, Type};
    let Expression::Paren(paren) = eval("#eval (1 : u8)") else {
        panic!("not in parentheses")
    };
    let Expression::Typed { expr, ty, .. } = *paren.inner else {
        panic!("not typed")
    };
    assert!(matches!(*expr, Expression::Literal(_)));
    assert!(
        matches!(ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Integer(Integer::Unsigned(pir::ty::Unsigned::U8)))
    );

    let Expression::Typed { ty, .. } = eval("#eval x : T") else {
        panic!("not typed")
    };
    assert!(matches!(ty, Type::Variable(t) if &*t.value == "T"));
}

#[test]
fn definitions_with_their_types() {
    use pir::{Command, Definition, Type};
    let mut kinds = commands("def a : bool := true type T := char").into_iter();
    let Some(Command::Definition(Definition::Expression { definition, .. })) = kinds.next() else {
        panic!("not an expression definition")
    };
    let typed_by = definition.typed_by.expect("typed");
    assert!(matches!(typed_by.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Bool));
    let Some(Command::Definition(Definition::Type { definition, .. })) = kinds.next() else {
        panic!("not a type definition")
    };
    assert_eq!(&*definition.name.value, "T");
    assert!(matches!(definition.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Char));
}

#[test]
fn a_command_or_a_character_found_with_its_token_name() {
    let [_, _, found] = only_error("#eval #check a");
    assert_eq!(found.as_deref(), Some("\"#check\""));
    let [_, _, found] = only_error("#eval 1 'c'");
    assert_eq!(found.as_deref(), Some("CHAR \"'c'\""));
}

#[test]
fn the_error_its_code_title_help_and_span() {
    let err = Vec::from(parse("#eval 1 'c'")).into_iter().next().unwrap();
    let header = Plain::default().message(&err.title(), Part::Head);
    assert_eq!((err.code(), header.as_str()), (2, "Parsing error"));
    assert_eq!(
        shown(err.help()).as_deref(),
        Some("write one of the expected tokens here, or start the next command")
    );
    // the token found
    let span = err.span();
    assert_eq!((span.start(), span.end()), (8, 11));
}

#[test]
fn tokens_without_end_of_input_give_an_empty_file() {
    let source = SourceId::File("test.snbx".into());
    let parsed = TokenStream::new(source.clone(), FileKind::Sandbox, Vec::new()).parse();
    let (file, errors): (_, Vec<_>) = parsed.into();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        (file.source().clone(), file.kind()),
        (source, FileKind::Sandbox)
    );
    assert!(file.end().is_none());
    assert!(sandbox(file).commands.is_empty());
}

#[test]
fn every_unsigned_integer_type_is_a_builtin_type() {
    use pir::ty::Unsigned::{U8, U16, U32, U64, U128, Usize};
    use pir::{Expression, Type};
    let types = [U8, U16, U32, U64, U128, Usize].map(pir::ty::BuiltinType::from);
    for (ty, expected) in ["u8", "u16", "u32", "u64", "u128", "usize"]
        .into_iter()
        .zip(types)
    {
        let Expression::Typed { ty, .. } = eval(&format!("#eval 1 : {ty}")) else {
            panic!("not typed")
        };
        assert!(matches!(ty, Type::Builtin(b) if b.value == expected));
    }
}

#[test]
fn a_decimal_is_a_literal() {
    use pir::{Expression, Literal};
    let Expression::Literal(token) = eval("#eval 1_0.5e-3f32") else {
        panic!("not a literal")
    };
    let Literal::Decimal(d) = token.value else {
        panic!("not a decimal")
    };
    assert_eq!(d.text, "1_0.5e-3f32");
    assert_eq!(d.suffix, Some(ir::builtin::Float::F32));
}

#[test]
fn the_floating_point_types_are_built_in_types() {
    use ir::builtin::{Float, Type as BuiltinType};
    for (text, float) in [("f32", Float::F32), ("f64", Float::F64)] {
        let pir::Expression::Typed { ty, .. } = eval(&format!("#eval 1.5 : {text}")) else {
            panic!("not typed")
        };
        assert!(matches!(ty, pir::Type::Builtin(b) if b.value == BuiltinType::Float(float)));
    }
}
