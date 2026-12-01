//! `Lowering`: the `sir::File` of a `pir::File`, its errors read by
//! `Diagnostic`

use diagnostic::Diagnostic as _;
use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part};
use ir::builtin::{Integer, Unsigned};
use ir::location::{FileKind, SourceId, Span, Spanned as _};
use ir::sir::printer::{Plain, Printer};
use ir::token::DocComment;
use ir::{pir, sir};
use num_bigint::BigInt;
use pass::lexing::Lexing as _;
use pass::lowering::{Error, Lowering as _};
use pass::parsing::Parsing as _;
use sir::ty::BuiltinType;
use std::ops::Range;

/// `src`, of `kind`, lexed, parsed and lowered, with every error
fn lowered(kind: FileKind, src: &str) -> Partial<sir::File, Error> {
    Result::from(src.lex(SourceId::File("test".into()), kind))
        .ok()
        .and_then(|tokens| Result::from(tokens.parse()).ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
        .lower()
}

/// `src`, a sandbox, lexed, parsed and lowered
fn lower(src: &str) -> sir::File {
    Result::from(lowered(FileKind::Sandbox, src)).unwrap_or_else(|_| panic!("an error in {src}"))
}

/// the commands of a sandbox
fn commands(file: sir::File) -> Vec<sir::Command> {
    match file.content {
        sir::Content::Sandbox(cmds) => cmds,
        sir::Content::Code(_) => panic!("a sandbox"),
    }
}

/// `src` lowered, then printed
fn printed(src: &str) -> String {
    Plain.string_of(&lower(src))
}

/// the last command of `src`
fn last(src: &str) -> sir::Command {
    commands(lower(src)).pop().expect("a command")
}

/// the span `range`
fn span(range: Range<u32>) -> Span {
    Span::new(range.start, range.end)
}

/// `value` at `range`
fn node<T>(value: T, range: Range<u32>) -> sir::Node<T> {
    sir::Node {
        value,
        span: span(range),
    }
}

/// a use of the type `name` at `range`
fn var_t(name: &str, range: Range<u32>) -> sir::Type {
    sir::Type::Variable(node(name.into(), range))
}

/// the name `name` defined at `range`
fn var_p(name: &str, range: Range<u32>) -> sir::Pattern {
    sir::Pattern::Variable(node(name.into(), range))
}

/// the built-in type `ty` at `range`
fn builtin_t(ty: BuiltinType, range: Range<u32>) -> sir::Type {
    sir::Type::Builtin(node(ty, range))
}

/// a use of the expression `name` at `range`
fn var_e(name: &str, range: Range<u32>) -> sir::Expression {
    sir::Expression::Variable(node(name.into(), range))
}

/// the constant `c` at `range`, alone in its expression
fn constant(c: sir::Constant, range: Range<u32>) -> sir::Expression {
    sir::Expression::Constant(node(c, range))
}

/// the number `value` at `range`
fn number(value: u8, range: Range<u32>) -> sir::Expression {
    constant(BigInt::from(value).into(), range)
}

/// the boolean `value` at `range`
fn boolean(value: bool, range: Range<u32>) -> sir::Expression {
    constant(sir::Constant::Bool(value), range)
}

/// the character `value` at `range`
fn character(value: char, range: Range<u32>) -> sir::Expression {
    constant(sir::Constant::Character(value), range)
}

fn doc(text: &str) -> Option<sir::Documentation> {
    Some(vec![text.to_string()].into())
}

#[test]
fn a_command_in_a_file_of_code_left_out() {
    let (file, errors): (_, Vec<_>) =
        lowered(FileKind::Code, "def x := 1\n#eval x\n#help x").into();
    let codes: Vec<_> = errors.iter().map(|err| (err.code(), err.span())).collect();
    // the whole command, keyword and dot
    assert_eq!(codes, [(2, span(11..18)), (2, span(19..26))]);
    let sir::Content::Code(defs) = file.content else {
        panic!("a file of code");
    };
    assert!(matches!(defs[..], [sir::Definition::Expression(_)]));
}

#[test]
fn the_error_of_a_command_in_a_file_of_code() {
    let errors = Vec::from(lowered(FileKind::Code, "#eval 1"));
    let printer = diagnostic::printer::Plain::default();
    let [title, text, recovery, help] = [
        (errors[0].title(), Part::Head),
        (errors[0].text(), Part::Text),
        (errors[0].recovery(), Part::Text),
        (errors[0].help(), Part::Text),
    ]
    .map(|(msg, part)| printer.message(&msg, part));
    assert_eq!(title, "Command outside a sandbox.");
    assert_eq!(text, "A file of code (`.scod`) has no command.");
    assert_eq!(recovery, "the command is left out");
    assert_eq!(
        help,
        "write the commands (`#eval`, `#check`, `#help`) in a `.snbx`, or in the TUI"
    );
}

#[test]
fn expressions() {
    let cases = [
        // an unknown name is no error here: nothing is resolved
        ("#eval x", var_e("x", 6..7)),
        ("#eval 42", number(42, 6..8)),
        // a suffix is kept on the number
        (
            "#eval 42u8",
            constant(
                sir::Constant::Number(sir::Number {
                    value: 42u8.into(),
                    suffix: Some(Unsigned::U8.into()),
                }),
                6..10,
            ),
        ),
        ("#eval true", boolean(true, 6..10)),
        ("#eval false", boolean(false, 6..11)),
        ("#eval 'c'", character('c', 6..9)),
        // the parentheses are dropped, with their span
        ("#eval ((x))", var_e("x", 8..9)),
        (
            "#eval x : T",
            sir::Expression::Typed {
                expr: Box::new(var_e("x", 6..7)),
                ty: var_t("T", 10..11),
            },
        ),
        (
            "#eval (x : T)",
            sir::Expression::Typed {
                expr: Box::new(var_e("x", 7..8)),
                ty: var_t("T", 11..12),
            },
        ),
        ("#eval (* one *) 1 (* still one *)", number(1, 16..17)),
    ];
    for (src, expected) in cases {
        assert_eq!(last(src), sir::Command::Eval(expected), "{src}");
    }
}

#[test]
fn definitions_and_help() {
    let cases = [
        (
            "(** the answer *)\ndef a : u16 := 42",
            sir::Command::Definition(sir::Definition::Expression(Box::new(
                sir::ExpressionDefinition {
                    doc: doc("the answer"),
                    pattern: var_p("a", 22..23),
                    ty: Some(builtin_t(
                        BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                        26..29,
                    )),
                    body: number(42, 33..35),
                },
            ))),
        ),
        (
            "type T := u16",
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::TypeDefinition {
                doc: None,
                name: node("T".into(), 5..6),
                ty: builtin_t(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                    10..13,
                ),
            }))),
        ),
        (
            "(** t *)\ntype T := u16",
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::TypeDefinition {
                doc: doc("t"),
                name: node("T".into(), 14..15),
                ty: builtin_t(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                    19..22,
                ),
            }))),
        ),
        ("#help y", sir::Command::Help(node("y".into(), 6..7))),
    ];
    for (src, expected) in cases {
        assert_eq!(last(src), expected, "{src}");
    }
}

#[test]
fn source_order_kept() {
    // the redefinition and the use before the definition stay as written
    let src = "#eval a\ndef a := 1\ndef a := 2";
    assert_eq!(printed(src), "eval a\ndef a := 1\ndef a := 2");
}

/// the documentation of the module and of each definition of `src`
fn docs(src: &str) -> (Option<sir::Documentation>, Vec<Option<sir::Documentation>>) {
    let file = lower(src);
    let module_doc = file.module_doc.clone();
    let defs = commands(file)
        .into_iter()
        .filter_map(|cmd| match cmd {
            sir::Command::Definition(sir::Definition::Expression(def)) => Some(def.doc),
            _ => None,
        })
        .collect();
    (module_doc, defs)
}

#[test]
fn documentation_of_the_module_or_of_the_definition() {
    let cases = [
        // stuck to the definition
        ("(** d *)\ndef a := 1", None, vec![doc("d")]),
        // followed by a blank line: the module
        ("(** m *)\n\ndef a := 1", doc("m"), vec![None]),
        ("(** m *)\n\n(** d *)\ndef a := 1", doc("m"), vec![doc("d")]),
        // a comment is not documentation
        ("(* c *)\n\ndef a := 1", None, vec![None]),
        ("(* c *)\ndef a := 1", None, vec![None]),
        // before a command too
        ("(** m *)\n\n#check a", doc("m"), vec![]),
        // a file with only its documentation
        ("(** m *)\n\n", doc("m"), vec![]),
        // after `a` on its line: before `b`, documents `b`
        (
            "def a := 1 (** x *)\ndef b := 2",
            None,
            vec![None, doc("x")],
        ),
        // further down and separated from `b`: attached to nothing (a
        // warning, beta.6)
        ("def a := 1\n(** x *)\n\ndef b := 2", None, vec![None, None]),
    ];
    for (src, module, defs) in cases {
        assert_eq!(docs(src), (module, defs), "{src}");
    }
}

#[test]
fn empty_file() {
    // parsed up to its end, or not (no `end`)
    let parsed = lower("");
    let (unparsed, _): (_, Vec<_>) = pir::File {
        source: SourceId::File("test.scod".into()),
        kind: FileKind::Code,
        commands: Vec::new(),
        end: None,
    }
    .lower()
    .into();
    // its kind kept
    assert_eq!(parsed.content, sir::Content::Sandbox(Vec::new()));
    assert_eq!(unparsed.content, sir::Content::Code(Vec::new()));
    for file in [parsed, unparsed] {
        assert_eq!(file.module_doc, None);
    }
}

#[test]
fn printed_with_its_documentation() {
    let src = "(** m *)\n\n(** d *)\ndef a := 1\n#eval a";
    assert_eq!(printed(src), "(** m *)\n\n(** d *)\ndef a := 1\neval a");
}

#[test]
fn a_documentation_read_as_markdown_or_kept() {
    let (read, _): (_, Vec<_>) = DocComment::Raw(" *a*".into()).lower().into();
    assert_eq!(
        read.blocks(),
        [sir::Block::Paragraph(vec![sir::Inline::Emphasis(vec![
            sir::Inline::Text("a".into())
        ])])]
    );
    let (kept, _): (_, Vec<_>) = DocComment::Markdown(read.clone()).lower().into();
    assert_eq!(kept, read);
}

#[test]
fn a_minus_on_a_number_is_a_negative_number() {
    assert_eq!(printed("#eval -5"), "eval -5");
    assert_eq!(printed("#eval -128i8"), "eval -128i8");
    // two minus are the number again, the span covers them all
    let sir::Command::Eval(expr) = last("#eval --5") else {
        panic!("not an eval")
    };
    assert_eq!(expr.span(), span(6..9));
    assert!(matches!(expr, sir::Expression::Constant(c)
        if c.value == sir::Constant::from(BigInt::from(5))));
}

#[test]
fn a_decimal_keeps_its_exact_value_and_suffix() {
    assert_eq!(printed("#eval 1.5"), "eval 1.5");
    assert_eq!(printed("#eval 1_000.25e-3"), "eval 1.00025");
    assert_eq!(printed("#eval 1.5f32"), "eval 1.5f32");
    // a point is shown even when the value is whole
    assert_eq!(printed("#eval 1."), "eval 1.0");
    assert_eq!(printed("#eval 1.e3f64"), "eval 1000.0f64");
    let sir::Command::Eval(sir::Expression::Constant(c)) = last("#eval 1.5f64") else {
        panic!("not a constant")
    };
    assert_eq!(
        c.value,
        sir::Constant::Decimal(sir::Decimal {
            value: "1.5".parse().unwrap(),
            suffix: Some(ir::builtin::Float::F64)
        })
    );
}

#[test]
fn a_minus_on_a_decimal_is_the_negative_decimal() {
    assert_eq!(printed("#eval -1.5"), "eval -1.5");
    assert_eq!(printed("#eval -(1.5f32)"), "eval -1.5f32");
    // two minus are the decimal again, the span covers them all
    assert_eq!(printed("#eval --1.5"), "eval 1.5");
    let sir::Command::Eval(expr) = last("#eval --1.5") else {
        panic!("not an eval")
    };
    assert_eq!(expr.span(), span(6..11));
}

#[test]
#[should_panic(expected = "the minus on anything but a number")]
fn a_minus_on_something_else_is_not_read_yet() {
    let _ = lowered(FileKind::Sandbox, "#eval -a");
}

#[test]
fn a_number_is_checked_against_its_suffix() {
    let codes = |src: &str| {
        let errors: Vec<_> = lowered(FileKind::Sandbox, src).into();
        errors.iter().map(|err| err.code()).collect::<Vec<_>>()
    };
    // the largest and the smallest of the type fit, the minus brings 128 back
    for src in [
        "#eval 255u8",
        "#eval 127i8",
        "#eval -128i8",
        "#eval -(128i8)",
        "#eval 0x7FFF_FFFFi32",
    ] {
        assert_eq!(codes(src), [], "{src}");
    }
    // above the largest, below the smallest, a negative unsigned
    for src in [
        "#eval 256u8",
        "#eval 128i8",
        "#eval -129i8",
        "#eval -5u8",
        "#eval --128i8",
    ] {
        assert_eq!(codes(src), [4], "{src}");
    }
}

#[test]
fn a_number_out_of_its_suffix_is_kept() {
    assert_eq!(printed_with_errors("#eval 256u8"), "eval 256u8");
    assert_eq!(printed_with_errors("#eval -5u8"), "eval -5u8");
    assert_eq!(printed_with_errors("#eval -200i8"), "eval -200i8");
}

/// `src` lowered with its errors, then printed
fn printed_with_errors(src: &str) -> String {
    let (file, _): (_, Vec<_>) = lowered(FileKind::Sandbox, src).into();
    Plain.string_of(&file)
}
